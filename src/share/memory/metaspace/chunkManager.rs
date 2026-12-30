/*
 * Port of OpenJDK 25 HotSpot metaspace::ChunkManager
 * (share/memory/metaspace/chunkManager.hpp / chunkManager.cpp)
 *
 * Buddy-allocator chunk manager backed by a `VirtualSpaceList` and
 * `FreeChunkListVector`. Handles chunk acquisition (splitting larger free or
 * root chunks), chunk return (coalescing with free buddies and uncommitting
 * granules), and in-place chunk enlargement.
 */

use crate::share::memory::metaspace::chunklevel::{
    check_valid_level, word_size_for_level, ChunkLevel, HIGHEST_CHUNK_LEVEL, ROOT_CHUNK_LEVEL,
};
use crate::share::memory::metaspace::commitLimiter::CommitLimiter;
use crate::share::memory::metaspace::freeChunkList::FreeChunkListVector;
use crate::share::memory::metaspace::internalStats::InternalStats;
use crate::share::memory::metaspace::metachunk::Metachunk;
use crate::share::memory::metaspace::metaspaceSettings::Settings;
use crate::share::memory::metaspace::virtualSpaceList::VirtualSpaceList;
use crate::share::memory::metaspace::virtualSpaceNode::VirtualSpaceNode;

/// Manages free and allocated `Metachunk`s across all buddy levels
/// (HotSpot `metaspace::ChunkManager`).
pub struct ChunkManager {
    name: &'static str,
    vslist: VirtualSpaceList,
    chunks: FreeChunkListVector,
    limiter: CommitLimiter,
}

impl ChunkManager {
    pub fn new(name: &'static str, vslist: VirtualSpaceList, commit_limit_words: usize) -> Self {
        Self {
            name,
            vslist,
            chunks: FreeChunkListVector::new(),
            limiter: CommitLimiter::new(commit_limit_words),
        }
    }

    #[inline]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    #[inline]
    pub fn vslist(&self) -> &VirtualSpaceList {
        &self.vslist
    }

    #[inline]
    pub fn limiter(&self) -> &CommitLimiter {
        &self.limiter
    }

    #[inline]
    pub fn total_num_chunks(&self) -> usize {
        self.chunks.num_chunks()
    }

    #[inline]
    pub fn total_word_size(&self) -> usize {
        self.chunks.word_size()
    }

    #[inline]
    pub fn total_committed_word_size(&self) -> usize {
        self.chunks.committed_word_size()
    }

    #[inline]
    pub fn num_chunks_at_level(&self, lvl: ChunkLevel) -> usize {
        self.chunks.num_chunks_at_level(lvl)
    }

    /// Acquires an in-use `Metachunk` with level in `[preferred_level, max_level]`
    /// and at least `min_committed_words` committed.
    ///
    /// Algorithm (matching HotSpot 25 `ChunkManager::get_chunk`):
    /// 1. Search freelist at `preferred_level` or larger (descending level), splitting if larger.
    /// 2. If none in freelist, allocate a fresh root chunk from `vslist` and split down.
    /// 3. If still none, search smaller chunks ascending up to `max_level`.
    /// 4. Ensure at least `min_committed_words` are committed in the owning `VirtualSpaceNode`.
    pub fn get_chunk(
        &mut self,
        preferred_level: ChunkLevel,
        max_level: ChunkLevel,
        min_committed_words: usize,
    ) -> *mut Metachunk {
        check_valid_level(preferred_level);
        check_valid_level(max_level);
        assert!(preferred_level <= max_level, "preferred_level > max_level");

        // 1. Try freelist at preferred_level or larger
        let mut c = self.chunks.search_chunk_descending(preferred_level);
        if !c.is_null() {
            InternalStats::inc_num_chunks_taken_from_freelist();
            unsafe {
                if (*c).level() < preferred_level {
                    let vsnode = (*c).vsnode() as *mut VirtualSpaceNode;
                    debug_assert!(!vsnode.is_null());
                    (*vsnode).split(preferred_level, c, &mut self.chunks);
                }
            }
        } else {
            // 2. Allocate fresh root chunk from VirtualSpaceList and split
            let root = self.vslist.allocate_root_chunk();
            if !root.is_null() {
                c = root;
                unsafe {
                    if (*c).level() < preferred_level {
                        let vsnode = (*c).vsnode() as *mut VirtualSpaceNode;
                        (*vsnode).split(preferred_level, c, &mut self.chunks);
                    }
                }
            } else if preferred_level < max_level {
                // 3. Fallback: try smaller chunks in [preferred_level + 1, max_level]
                c = self.chunks.search_chunk_ascending(preferred_level + 1, max_level);
                if !c.is_null() {
                    InternalStats::inc_num_chunks_taken_from_freelist();
                }
            }
        }

        if c.is_null() {
            return std::ptr::null_mut();
        }

        unsafe {
            (*c).set_in_use();
            (*c).reset_used_words();

            let needed = min_committed_words.min((*c).word_size());
            if (*c).committed_words() < needed {
                let vsnode = (*c).vsnode() as *mut VirtualSpaceNode;
                if !(*vsnode).ensure_range_is_committed((*c).base(), needed, &self.limiter) {
                    // Roll back chunk to freelist on commit limit hit
                    (*c).set_free();
                    self.return_chunk_internal(c);
                    return std::ptr::null_mut();
                }
                (*c).ensure_committed_local(needed);
            }
        }
        c
    }

    /// Commits additional words inside an in-use chunk `c`.
    ///
    /// # Safety
    /// `c` must be an in-use chunk owned by this `ChunkManager`.
    pub unsafe fn ensure_chunk_committed(
        &mut self,
        c: *mut Metachunk,
        new_committed_words: usize,
    ) -> bool {
        unsafe {
            let target = new_committed_words.min((*c).word_size());
            if target <= (*c).committed_words() {
                return true;
            }
            let vsnode = (*c).vsnode() as *mut VirtualSpaceNode;
            if !(*vsnode).ensure_range_is_committed((*c).base(), target, &self.limiter) {
                return false;
            }
            (*c).ensure_committed_local(target);
            true
        }
    }

    /// Returns an in-use chunk `c` to the `ChunkManager`, coalescing with free
    /// buddies and uncommitting if the resulting chunk is >= 1 commit granule.
    ///
    /// # Safety
    /// `c` must be a valid in-use chunk previously obtained from this `ChunkManager`.
    pub unsafe fn return_chunk(&mut self, c: *mut Metachunk) {
        debug_assert!(!c.is_null());
        unsafe {
            (*c).reset_used_words();
            (*c).set_free();
            self.return_chunk_internal(c);
        }
        InternalStats::inc_num_chunks_returned_to_freelist();
    }

    unsafe fn return_chunk_internal(&mut self, c: *mut Metachunk) {
        unsafe {
            let vsnode = (*c).vsnode() as *mut VirtualSpaceNode;
            let merged = (*vsnode).merge(c, &mut self.chunks);

            // Uncommit merged chunk if it spans at least one commit granule
            if (*merged).word_size() >= Settings::commit_granule_words()
                && (*merged).committed_words() > 0
            {
                (*vsnode).uncommit_range((*merged).base(), (*merged).word_size(), &self.limiter);
                (*merged).uncommit_local();
            }

            self.chunks.add(merged);
        }
    }

    /// Attempts to double the size of an in-use chunk `c` in place by absorbing
    /// its free right-hand buddy.
    ///
    /// # Safety
    /// `c` must be a valid in-use chunk belonging to this `ChunkManager`.
    pub unsafe fn attempt_enlarge_chunk(&mut self, c: *mut Metachunk) -> bool {
        if !Settings::enlarge_chunks_in_place() {
            return false;
        }
        unsafe {
            let vsnode = (*c).vsnode() as *mut VirtualSpaceNode;
            (*vsnode).attempt_enlarge_chunk(c, &mut self.chunks)
        }
    }

    /// Purges completely free `VirtualSpaceNode`s when possible.
    pub fn purge(&mut self) -> usize {
        self.vslist.purge(&mut self.chunks, &self.limiter)
    }

    /// Convenience helper for acquiring a single chunk at an exact level.
    pub fn get_chunk_at_level(&mut self, level: ChunkLevel) -> *mut Metachunk {
        self.get_chunk(level, HIGHEST_CHUNK_LEVEL, word_size_for_level(level))
    }

    /// Returns root chunk level constant for callers.
    pub const fn root_level() -> ChunkLevel {
        ROOT_CHUNK_LEVEL
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::share::memory::metaspace::chunklevel::{
        CHUNK_LEVEL_16K, CHUNK_LEVEL_16M, CHUNK_LEVEL_4K, CHUNK_LEVEL_8K, MAX_CHUNK_WORD_SIZE,
    };

    #[test]
    fn chunk_manager_buddy_split_merge_and_enlarge() {
        let vslist = VirtualSpaceList::new_expandable_with_node_size("test", MAX_CHUNK_WORD_SIZE);
        let mut cm = ChunkManager::new("test-cm", vslist, 0);

        // Allocate two 4K chunks -> splits 16M root all the way down to 4K
        let c1 = cm.get_chunk(CHUNK_LEVEL_4K, CHUNK_LEVEL_4K, word_size_for_level(CHUNK_LEVEL_4K));
        assert!(!c1.is_null());
        unsafe {
            assert_eq!((*c1).level(), CHUNK_LEVEL_4K);
            assert!((*c1).is_in_use());
            assert_eq!((*c1).committed_words(), word_size_for_level(CHUNK_LEVEL_4K));
        }

        let c2 = cm.get_chunk(CHUNK_LEVEL_4K, CHUNK_LEVEL_4K, word_size_for_level(CHUNK_LEVEL_4K));
        assert!(!c2.is_null());
        unsafe {
            assert_eq!((*c2).level(), CHUNK_LEVEL_4K);
            assert_eq!((*c1).next_in_vs, c2);
        }

        // Return c2, then enlarge c1 in place from 4K -> 8K -> 16K
        unsafe {
            cm.return_chunk(c2);
            assert!(cm.attempt_enlarge_chunk(c1));
            assert_eq!((*c1).level(), CHUNK_LEVEL_8K);
            assert!(cm.attempt_enlarge_chunk(c1));
            assert_eq!((*c1).level(), CHUNK_LEVEL_16K);

            // Return c1 -> coalesces all the way back to a single 16M root chunk!
            cm.return_chunk(c1);
        }

        assert_eq!(cm.total_num_chunks(), 1);
        assert_eq!(cm.num_chunks_at_level(CHUNK_LEVEL_16M), 1);
        assert_eq!(cm.total_committed_word_size(), 0);
    }
}

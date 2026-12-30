/*
 * Port of OpenJDK 25 HotSpot metaspace::MetaspaceArena
 * (share/memory/metaspace/metaspaceArena.hpp / metaspaceArena.cpp)
 *
 * Per-ClassLoaderData allocator: bump-allocates from the current `Metachunk`,
 * recycles deallocated blocks via `FreeBlocks` (`BinList32` + `BlockTree`),
 * attempts in-place chunk enlargement, and salvages leftover tail words when
 * retiring a chunk.
 */

use crate::share::memory::allocation::MetaWord;
use crate::share::memory::metaspace::chunklevel::{
    level_fitting_word_size, word_size_for_level, ChunkLevel, INVALID_CHUNK_LEVEL,
};
use crate::share::memory::metaspace::chunkManager::ChunkManager;
use crate::share::memory::metaspace::freeBlocks::FreeBlocks;
use crate::share::memory::metaspace::internalStats::InternalStats;
use crate::share::memory::metaspace::metablock::MetaBlock;
use crate::share::memory::metaspace::metachunk::Metachunk;
use crate::share::memory::metaspace::metachunkList::MetachunkList;
use crate::share::memory::metaspace::metaspaceArenaGrowthPolicy::ArenaGrowthPolicy;
use crate::share::memory::metaspace::metaspaceCommon::get_raw_word_size_for_requested_word_size;

/// Per-loader Metaspace allocator (HotSpot `metaspace::MetaspaceArena`).
pub struct MetaspaceArena {
    name: String,
    growth_policy: ArenaGrowthPolicy,
    chunks: MetachunkList,
    fbl: Option<Box<FreeBlocks>>,
    total_used_words: usize,
}

impl MetaspaceArena {
    pub fn new(growth_policy: ArenaGrowthPolicy, name: impl Into<String>) -> Self {
        InternalStats::inc_num_arena_births();
        Self {
            name: name.into(),
            growth_policy,
            chunks: MetachunkList::new(),
            fbl: None,
            total_used_words: 0,
        }
    }

    #[inline]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[inline]
    pub fn current_chunk(&self) -> *mut Metachunk {
        self.chunks.first()
    }

    #[inline]
    pub fn num_chunks(&self) -> usize {
        self.chunks.count()
    }

    #[inline]
    pub fn used_words(&self) -> usize {
        self.total_used_words
    }

    #[inline]
    pub fn committed_words(&self) -> usize {
        self.chunks.calc_committed_word_size()
    }

    #[inline]
    pub fn reserved_words(&self) -> usize {
        self.chunks.calc_word_size()
    }

    #[inline]
    pub fn free_blocks_word_size(&self) -> usize {
        self.fbl.as_ref().map_or(0, |f| f.total_size())
    }

    #[inline]
    pub fn free_blocks_count(&self) -> usize {
        self.fbl.as_ref().map_or(0, |f| f.count())
    }

    fn next_chunk_level(&self) -> ChunkLevel {
        self.growth_policy.get_level_at_step(self.chunks.count())
    }

    fn salvage_chunk(&mut self, c: *mut Metachunk) {
        if c.is_null() {
            return;
        }
        unsafe {
            let remaining = (*c).free_below_committed_words();
            if remaining >= FreeBlocks::MIN_WORD_SIZE {
                let p = (*c).allocate(remaining);
                if !p.is_null() {
                    self.total_used_words += remaining;
                    self.add_allocation_to_fbl(MetaBlock::new(p, remaining));
                }
            }
        }
        InternalStats::inc_num_chunks_retired();
    }

    fn add_allocation_to_fbl(&mut self, mb: MetaBlock) {
        if mb.is_empty() {
            return;
        }
        let fbl = self.fbl.get_or_insert_with(|| Box::new(FreeBlocks::new()));
        unsafe {
            fbl.add_block(mb);
        }
    }

    /// Allocates `requested_word_size` MetaWords from this arena using `cm` for
    /// chunk expansion/enlargement when needed. Returns null on OOM.
    pub fn allocate(&mut self, cm: &mut ChunkManager, requested_word_size: usize) -> *mut MetaWord {
        if requested_word_size == 0 {
            return std::ptr::null_mut();
        }
        let raw_word_size = get_raw_word_size_for_requested_word_size(requested_word_size);

        // 1. Try reusing a previously deallocated block from FreeBlocks
        if let Some(fbl) = self.fbl.as_mut() {
            if !fbl.is_empty() {
                let b = fbl.remove_block(raw_word_size);
                if b.is_nonempty() {
                    InternalStats::inc_num_allocs_from_deallocated_blocks();
                    InternalStats::inc_num_allocs();
                    return b.base();
                }
            }
        }

        // 2. Try bump-allocating from current chunk (committing or enlarging in place if needed)
        let cur = self.current_chunk();
        if !cur.is_null() {
            unsafe {
                if (*cur).free_words() < raw_word_size {
                    // Attempt in-place chunk enlargement
                    if cm.attempt_enlarge_chunk(cur) {
                        // Fall through to commit/allocate check below
                    }
                }
                if (*cur).free_words() >= raw_word_size {
                    if (*cur).free_below_committed_words() < raw_word_size {
                        let needed = (*cur).used_words() + raw_word_size;
                        if !cm.ensure_chunk_committed(cur, needed) {
                            return std::ptr::null_mut();
                        }
                    }
                    let p = (*cur).allocate(raw_word_size);
                    if !p.is_null() {
                        self.total_used_words += raw_word_size;
                        InternalStats::inc_num_allocs();
                        return p;
                    }
                }
            }
        }

        // 3. Retire current chunk (salvaging remaining committed words into FreeBlocks)
        //    and acquire a fresh chunk from ChunkManager.
        let fitting_lvl = level_fitting_word_size(raw_word_size);
        if fitting_lvl == INVALID_CHUNK_LEVEL {
            return std::ptr::null_mut();
        }
        let preferred_lvl = self.next_chunk_level().min(fitting_lvl);
        let max_lvl = fitting_lvl;
        let min_committed = raw_word_size.min(word_size_for_level(preferred_lvl));

        let new_chunk = cm.get_chunk(preferred_lvl, max_lvl, min_committed);
        if new_chunk.is_null() {
            return std::ptr::null_mut();
        }

        if !cur.is_null() {
            self.salvage_chunk(cur);
        }

        unsafe {
            self.chunks.add(new_chunk);
            let p = (*new_chunk).allocate(raw_word_size);
            if !p.is_null() {
                self.total_used_words += raw_word_size;
                InternalStats::inc_num_allocs();
            }
            p
        }
    }

    /// Returns a prematurely freed block `[p, p + word_size)` to `FreeBlocks` for reuse.
    ///
    /// # Safety
    /// `p` must have been allocated from this arena with `word_size` words.
    pub unsafe fn deallocate(&mut self, p: *mut MetaWord, word_size: usize) {
        if p.is_null() || word_size == 0 {
            return;
        }
        let raw_word_size = get_raw_word_size_for_requested_word_size(word_size);
        self.add_allocation_to_fbl(MetaBlock::new(p, raw_word_size));
        InternalStats::inc_num_deallocs();
    }

    /// Returns all chunks owned by this arena back to `cm`.
    pub fn destroy(&mut self, cm: &mut ChunkManager) {
        self.fbl = None;
        while let Some(c) = {
            let first = self.chunks.remove_first();
            if first.is_null() { None } else { Some(first) }
        } {
            unsafe {
                cm.return_chunk(c);
            }
        }
        self.total_used_words = 0;
        InternalStats::inc_num_arena_deaths();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::share::memory::metaspace::chunklevel::MAX_CHUNK_WORD_SIZE;
    use crate::share::memory::metaspace::metaspaceArenaGrowthPolicy::MetaspaceSpaceType;
    use crate::share::memory::metaspace::virtualSpaceList::VirtualSpaceList;

    #[test]
    fn metaspace_arena_alloc_dealloc_reuse_and_destroy() {
        let vslist = VirtualSpaceList::new_expandable_with_node_size("arena-test", MAX_CHUNK_WORD_SIZE);
        let mut cm = ChunkManager::new("arena-test-cm", vslist, 0);
        let policy = ArenaGrowthPolicy::policy_for_space_type(
            MetaspaceSpaceType::StandardMetaspaceType,
            false,
        );
        let mut arena = MetaspaceArena::new(policy, "test-loader");

        let p1 = arena.allocate(&mut cm, 16);
        let p2 = arena.allocate(&mut cm, 64);
        assert!(!p1.is_null() && !p2.is_null());
        assert_ne!(p1, p2);
        assert!(arena.used_words() >= 80);

        // Deallocate p1 and allocate 16 words again -> should reuse p1 from FreeBlocks!
        unsafe {
            arena.deallocate(p1, 16);
        }
        assert_eq!(arena.free_blocks_word_size(), 16);
        let p3 = arena.allocate(&mut cm, 16);
        assert_eq!(p3, p1);
        assert_eq!(arena.free_blocks_word_size(), 0);

        // Allocate a larger block forcing chunk growth/enlargement
        let big = arena.allocate(&mut cm, 2048);
        assert!(!big.is_null());

        // Destroy returns all chunks to ChunkManager and coalesces back to 1 root chunk
        arena.destroy(&mut cm);
        assert_eq!(arena.num_chunks(), 0);
        assert_eq!(cm.total_num_chunks(), 1);
    }
}

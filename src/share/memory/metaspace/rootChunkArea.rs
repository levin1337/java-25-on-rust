/*
 * Port of OpenJDK 25 HotSpot metaspace::RootChunkArea / RootChunkAreaLUT
 * (share/memory/metaspace/rootChunkArea.hpp / rootChunkArea.cpp)
 *
 * Manages a single 16 MB root chunk and its binary buddy tree of split
 * `Metachunk`s linked via `prev_in_vs` / `next_in_vs`.
 */

use crate::share::memory::allocation::{pointer_delta, MetaWord};
use crate::share::memory::metaspace::chunkHeaderPool::ChunkHeaderPool;
use crate::share::memory::metaspace::chunklevel::{
    byte_size_for_level, check_valid_level, word_size_for_level, ChunkLevel, MAX_CHUNK_WORD_SIZE,
    ROOT_CHUNK_LEVEL,
};
use crate::share::memory::metaspace::freeChunkList::FreeChunkListVector;
use crate::share::memory::metaspace::internalStats::InternalStats;
use crate::share::memory::metaspace::metachunk::Metachunk;

/// Manages the binary buddy tree inside one root chunk (`MAX_CHUNK_WORD_SIZE` words)
/// (HotSpot `metaspace::RootChunkArea`).
pub struct RootChunkArea {
    base: *mut MetaWord,
    first_chunk: *mut Metachunk,
}

unsafe impl Send for RootChunkArea {}

impl RootChunkArea {
    pub const fn new(base: *mut MetaWord) -> Self {
        Self {
            base,
            first_chunk: std::ptr::null_mut(),
        }
    }

    #[inline]
    pub const fn base(&self) -> *mut MetaWord {
        self.base
    }

    #[inline]
    pub const fn word_size(&self) -> usize {
        MAX_CHUNK_WORD_SIZE
    }

    #[inline]
    pub fn end(&self) -> *mut MetaWord {
        self.base.wrapping_add(MAX_CHUNK_WORD_SIZE)
    }

    #[inline]
    pub const fn first_chunk(&self) -> *mut Metachunk {
        self.first_chunk
    }

    #[inline]
    pub fn is_free(&self) -> bool {
        if self.first_chunk.is_null() {
            return true;
        }
        unsafe { (*self.first_chunk).is_root_chunk() && (*self.first_chunk).is_free() }
    }

    #[inline]
    pub fn contains(&self, p: *const MetaWord) -> bool {
        let addr = p as usize;
        addr >= (self.base as usize) && addr < (self.end() as usize)
    }

    /// True if `c` is the left (leader) half of its buddy pair within this root area.
    #[inline]
    pub fn is_leader(&self, c: *const Metachunk) -> bool {
        unsafe {
            let lvl = (*c).level();
            if lvl == ROOT_CHUNK_LEVEL {
                return true;
            }
            let parent_bytes = byte_size_for_level(lvl - 1);
            let rel_bytes = ((*c).base() as usize) - (self.base as usize);
            (rel_bytes & (parent_bytes - 1)) == 0
        }
    }

    /// Allocates the root chunk header for this area (must currently have `first_chunk == null`).
    pub fn alloc_root_chunk(&mut self, vsnode: *mut u8) -> *mut Metachunk {
        debug_assert!(self.first_chunk.is_null(), "RootChunkArea already allocated");
        let c = ChunkHeaderPool::global().lock().allocate_chunk_header();
        unsafe {
            (*c).initialize(self.base, ROOT_CHUNK_LEVEL, vsnode);
        }
        self.first_chunk = c;
        c
    }

    /// Splits a single chunk `c` in half into `(c, buddy)` at `c.level() + 1`,
    /// wiring `prev_in_vs` / `next_in_vs` and splitting committed words accurately.
    unsafe fn split_chunk_once(&mut self, c: *mut Metachunk) -> *mut Metachunk {
        let new_header = ChunkHeaderPool::global().lock().allocate_chunk_header();
        unsafe {
            let old_committed = (*c).committed_words();
            let vsnode = (*c).vsnode();
            (*c).inc_level();
            let half_words = (*c).word_size();

            (*new_header).initialize((*c).base().add(half_words), (*c).level(), vsnode);
            (*new_header).set_free();

            // Distribute committed_words across leader (c) and follower (new_header)
            if old_committed > half_words {
                (*c).set_committed_words(half_words);
                (*new_header).set_committed_words(old_committed - half_words);
            } else {
                (*c).set_committed_words(old_committed);
                (*new_header).set_committed_words(0);
            }

            // Splice new_header right after c in the virtual-space doubly-linked list
            let old_next = (*c).next_in_vs;
            (*c).next_in_vs = new_header;
            (*new_header).prev_in_vs = c;
            (*new_header).next_in_vs = old_next;
            if !old_next.is_null() {
                (*old_next).prev_in_vs = new_header;
            }
        }
        InternalStats::inc_num_chunk_splits();
        new_header
    }

    /// Recursively splits `c` down to `target_level`, placing every right-hand
    /// splinter buddy into `freelist`.
    ///
    /// # Safety
    /// `c` must belong to this `RootChunkArea`, be free, and have `c.level() < target_level`.
    pub unsafe fn split(
        &mut self,
        target_level: ChunkLevel,
        c: *mut Metachunk,
        freelist: &mut FreeChunkListVector,
    ) {
        check_valid_level(target_level);
        unsafe {
            debug_assert!((*c).is_free());
            debug_assert!((*c).level() < target_level);
            while (*c).level() < target_level {
                let splinter = self.split_chunk_once(c);
                freelist.add(splinter);
            }
        }
    }

    /// Merges `c` recursively with its free buddy as far up the buddy tree as possible,
    /// removing merged buddies from `freelist` and returning their dead headers to
    /// `ChunkHeaderPool`. Returns the resulting merged chunk (not yet added to `freelist`).
    ///
    /// # Safety
    /// `c` must belong to this `RootChunkArea`, be free, and not currently be in `freelist`.
    pub unsafe fn merge(
        &mut self,
        mut c: *mut Metachunk,
        freelist: &mut FreeChunkListVector,
    ) -> *mut Metachunk {
        unsafe {
            debug_assert!((*c).is_free());
            while !(*c).is_root_chunk() {
                let is_leader = self.is_leader(c);
                let buddy = if is_leader {
                    (*c).next_in_vs
                } else {
                    (*c).prev_in_vs
                };

                if buddy.is_null() || !(*buddy).is_free() || (*buddy).level() != (*c).level() {
                    break;
                }

                // Remove buddy from freelist before coalescing
                freelist.remove(buddy);

                let (leader, follower) = if is_leader { (c, buddy) } else { (buddy, c) };
                let leader_ws = (*leader).word_size();
                let new_committed = if (*leader).committed_words() == leader_ws {
                    leader_ws + (*follower).committed_words()
                } else {
                    (*leader).committed_words()
                };

                // Unlink follower from virtual-space doubly-linked list
                let after = (*follower).next_in_vs;
                (*leader).next_in_vs = after;
                if !after.is_null() {
                    (*after).prev_in_vs = leader;
                }

                (*leader).dec_level();
                (*leader).set_committed_words(new_committed);

                // Return dead follower header to pool
                ChunkHeaderPool::global().lock().return_chunk_header(follower);
                InternalStats::inc_num_chunk_merges();

                c = leader;
            }
            c
        }
    }

    /// Attempts to double the size of an in-use leader chunk `c` in place by
    /// absorbing its free right-hand buddy from `freelist`.
    ///
    /// # Safety
    /// `c` must belong to this `RootChunkArea` and be in-use.
    pub unsafe fn attempt_enlarge_chunk(
        &mut self,
        c: *mut Metachunk,
        freelist: &mut FreeChunkListVector,
    ) -> bool {
        unsafe {
            if (*c).is_root_chunk() || !self.is_leader(c) {
                return false;
            }
            let buddy = (*c).next_in_vs;
            if buddy.is_null() || !(*buddy).is_free() || (*buddy).level() != (*c).level() {
                return false;
            }
            freelist.remove(buddy);

            let leader_ws = (*c).word_size();
            let new_committed = if (*c).committed_words() == leader_ws {
                leader_ws + (*buddy).committed_words()
            } else {
                (*c).committed_words()
            };

            let after = (*buddy).next_in_vs;
            (*c).next_in_vs = after;
            if !after.is_null() {
                (*after).prev_in_vs = c;
            }

            (*c).dec_level();
            (*c).set_committed_words(new_committed);
            ChunkHeaderPool::global().lock().return_chunk_header(buddy);
            InternalStats::inc_num_chunks_enlarged();
            true
        }
    }

    /// Returns the `RootChunkArea`'s chunk count (for diagnostics/tests).
    pub fn num_chunks(&self) -> usize {
        let mut count = 0;
        let mut cur = self.first_chunk;
        while !cur.is_null() {
            count += 1;
            cur = unsafe { (*cur).next_in_vs };
        }
        count
    }

    /// Releases all headers in this area back to `ChunkHeaderPool` (called on node destruction).
    pub fn free_all_headers(&mut self) {
        let mut cur = self.first_chunk;
        self.first_chunk = std::ptr::null_mut();
        let mut pool = ChunkHeaderPool::global().lock();
        while !cur.is_null() {
            unsafe {
                let next = (*cur).next_in_vs;
                pool.return_chunk_header(cur);
                cur = next;
            }
        }
    }
}

/// Lookup table mapping any address in a `VirtualSpaceNode` to its owning `RootChunkArea`
/// (HotSpot `metaspace::RootChunkAreaLUT`).
pub struct RootChunkAreaLUT {
    base: *mut MetaWord,
    areas: Vec<RootChunkArea>,
}

unsafe impl Send for RootChunkAreaLUT {}

impl RootChunkAreaLUT {
    pub fn new(base: *mut MetaWord, word_size: usize) -> Self {
        assert_eq!(
            word_size % MAX_CHUNK_WORD_SIZE,
            0,
            "RootChunkAreaLUT: word_size must be a multiple of MAX_CHUNK_WORD_SIZE"
        );
        let num = word_size / MAX_CHUNK_WORD_SIZE;
        let mut areas = Vec::with_capacity(num);
        for i in 0..num {
            areas.push(RootChunkArea::new(base.wrapping_add(i * MAX_CHUNK_WORD_SIZE)));
        }
        Self { base, areas }
    }

    #[inline]
    pub fn num_areas(&self) -> usize {
        self.areas.len()
    }

    #[inline]
    pub fn get_area_by_index(&self, idx: usize) -> &RootChunkArea {
        &self.areas[idx]
    }

    #[inline]
    pub fn get_area_by_index_mut(&mut self, idx: usize) -> &mut RootChunkArea {
        &mut self.areas[idx]
    }

    #[inline]
    pub fn get_area_by_address(&self, p: *const MetaWord) -> &RootChunkArea {
        let off = pointer_delta(p, self.base);
        &self.areas[off / MAX_CHUNK_WORD_SIZE]
    }

    #[inline]
    pub fn get_area_by_address_mut(&mut self, p: *const MetaWord) -> &mut RootChunkArea {
        let off = pointer_delta(p, self.base);
        &mut self.areas[off / MAX_CHUNK_WORD_SIZE]
    }

    pub fn free_all_headers(&mut self) {
        for area in &mut self.areas {
            area.free_all_headers();
        }
    }
}

/// Helper to compute word size of a buddy level.
#[inline]
pub const fn buddy_word_size(level: ChunkLevel) -> usize {
    word_size_for_level(level)
}

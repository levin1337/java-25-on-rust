/*
 * Port of OpenJDK 25 HotSpot metaspace::FreeChunkList / FreeChunkListVector
 * (share/memory/metaspace/freeChunkList.hpp / freeChunkList.cpp)
 *
 * Doubly-linked free chunk list per buddy level. Committed chunks are added
 * at the front and uncommitted chunks at the back so allocations naturally
 * prefer already-committed memory.
 */

use crate::share::memory::metaspace::chunklevel::{
    check_valid_level, ChunkLevel, HIGHEST_CHUNK_LEVEL, LOWEST_CHUNK_LEVEL, NUM_CHUNK_LEVELS,
};
use crate::share::memory::metaspace::counters::{SizeAtomicCounter, SizeCounter};
use crate::share::memory::metaspace::metachunk::Metachunk;

/// Doubly-linked free list of `Metachunk`s at a single buddy level (HotSpot `FreeChunkList`).
#[derive(Debug)]
pub struct FreeChunkList {
    first: *mut Metachunk,
    last: *mut Metachunk,
    num_chunks: SizeCounter,
    committed_word_size: SizeAtomicCounter,
}

unsafe impl Send for FreeChunkList {}

impl Default for FreeChunkList {
    fn default() -> Self {
        Self::new()
    }
}

impl FreeChunkList {
    pub const fn new() -> Self {
        Self {
            first: std::ptr::null_mut(),
            last: std::ptr::null_mut(),
            num_chunks: SizeCounter::new(),
            committed_word_size: SizeAtomicCounter::new(),
        }
    }

    #[inline]
    pub const fn first(&self) -> *mut Metachunk {
        self.first
    }

    #[inline]
    pub const fn last(&self) -> *mut Metachunk {
        self.last
    }

    #[inline]
    pub const fn num_chunks(&self) -> usize {
        self.num_chunks.get()
    }

    #[inline]
    pub fn committed_word_size(&self) -> usize {
        self.committed_word_size.get()
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.first.is_null()
    }

    unsafe fn add_front(&mut self, c: *mut Metachunk) {
        unsafe {
            (*c).prev = std::ptr::null_mut();
            (*c).next = self.first;
            if !self.first.is_null() {
                (*self.first).prev = c;
            } else {
                self.last = c;
            }
            self.first = c;
        }
    }

    unsafe fn add_back(&mut self, c: *mut Metachunk) {
        unsafe {
            (*c).next = std::ptr::null_mut();
            (*c).prev = self.last;
            if !self.last.is_null() {
                (*self.last).next = c;
            } else {
                self.first = c;
            }
            self.last = c;
        }
    }

    /// Adds `c` to the front if committed, or to the back if completely uncommitted.
    ///
    /// # Safety
    /// `c` must be a valid free `Metachunk` not currently in any list.
    pub unsafe fn add(&mut self, c: *mut Metachunk) {
        debug_assert!(!c.is_null());
        unsafe {
            debug_assert!((*c).is_free());
            if (*c).committed_words() > 0 {
                self.add_front(c);
            } else {
                self.add_back(c);
            }
            self.num_chunks.increment();
            self.committed_word_size.increment_by((*c).committed_words());
        }
    }

    /// Removes `c` from anywhere in the doubly-linked list.
    ///
    /// # Safety
    /// `c` must currently reside in this list.
    pub unsafe fn remove(&mut self, c: *mut Metachunk) {
        debug_assert!(!c.is_null());
        unsafe {
            let prev = (*c).prev;
            let next = (*c).next;
            if !prev.is_null() {
                (*prev).next = next;
            } else {
                self.first = next;
            }
            if !next.is_null() {
                (*next).prev = prev;
            } else {
                self.last = prev;
            }
            (*c).prev = std::ptr::null_mut();
            (*c).next = std::ptr::null_mut();
            self.num_chunks.decrement();
            self.committed_word_size.decrement_by((*c).committed_words());
        }
    }

    /// Removes and returns the front (most likely committed) chunk, or null if empty.
    pub fn remove_first(&mut self) -> *mut Metachunk {
        if self.first.is_null() {
            return std::ptr::null_mut();
        }
        let c = self.first;
        unsafe {
            self.remove(c);
        }
        c
    }

    pub fn contains(&self, c: *const Metachunk) -> bool {
        let mut cur = self.first;
        while !cur.is_null() {
            if cur as *const Metachunk == c {
                return true;
            }
            cur = unsafe { (*cur).next };
        }
        false
    }
}

/// Array of `NUM_CHUNK_LEVELS` `FreeChunkList`s indexed by `ChunkLevel`
/// (HotSpot `FreeChunkListVector`).
pub struct FreeChunkListVector {
    lists: [FreeChunkList; NUM_CHUNK_LEVELS],
}

impl Default for FreeChunkListVector {
    fn default() -> Self {
        Self::new()
    }
}

impl FreeChunkListVector {
    pub const fn new() -> Self {
        Self {
            lists: [const { FreeChunkList::new() }; NUM_CHUNK_LEVELS],
        }
    }

    #[inline]
    pub fn list_for_level(&self, lvl: ChunkLevel) -> &FreeChunkList {
        check_valid_level(lvl);
        &self.lists[lvl as usize]
    }

    #[inline]
    pub fn list_for_level_mut(&mut self, lvl: ChunkLevel) -> &mut FreeChunkList {
        check_valid_level(lvl);
        &mut self.lists[lvl as usize]
    }

    /// Adds `c` to the list corresponding to `c.level()`.
    ///
    /// # Safety
    /// `c` must be a valid free `Metachunk`.
    pub unsafe fn add(&mut self, c: *mut Metachunk) {
        let lvl = unsafe { (*c).level() };
        unsafe {
            self.list_for_level_mut(lvl).add(c);
        }
    }

    /// Removes `c` from the list corresponding to `c.level()`.
    ///
    /// # Safety
    /// `c` must currently reside in the list for its level.
    pub unsafe fn remove(&mut self, c: *mut Metachunk) {
        let lvl = unsafe { (*c).level() };
        unsafe {
            self.list_for_level_mut(lvl).remove(c);
        }
    }

    /// Removes and returns the first chunk at `lvl`, or null if empty.
    pub fn remove_first(&mut self, lvl: ChunkLevel) -> *mut Metachunk {
        self.list_for_level_mut(lvl).remove_first()
    }

    /// Searches for a free chunk at `lvl` or larger (descending level numbers down to `ROOT_CHUNK_LEVEL`).
    pub fn search_chunk_descending(&mut self, lvl: ChunkLevel) -> *mut Metachunk {
        check_valid_level(lvl);
        let mut cur = lvl;
        while cur >= LOWEST_CHUNK_LEVEL {
            let c = self.remove_first(cur);
            if !c.is_null() {
                return c;
            }
            cur -= 1;
        }
        std::ptr::null_mut()
    }

    /// Searches for a free chunk from `lvl` up to `max_lvl` (smaller chunks).
    pub fn search_chunk_ascending(&mut self, lvl: ChunkLevel, max_lvl: ChunkLevel) -> *mut Metachunk {
        check_valid_level(lvl);
        check_valid_level(max_lvl);
        let mut cur = lvl;
        while cur <= max_lvl && cur <= HIGHEST_CHUNK_LEVEL {
            let c = self.remove_first(cur);
            if !c.is_null() {
                return c;
            }
            cur += 1;
        }
        std::ptr::null_mut()
    }

    pub fn num_chunks_at_level(&self, lvl: ChunkLevel) -> usize {
        self.list_for_level(lvl).num_chunks()
    }

    pub fn num_chunks(&self) -> usize {
        self.lists.iter().map(|l| l.num_chunks()).sum()
    }

    pub fn word_size(&self) -> usize {
        use crate::share::memory::metaspace::chunklevel::word_size_for_level;
        self.lists
            .iter()
            .enumerate()
            .map(|(lvl, l)| l.num_chunks() * word_size_for_level(lvl as ChunkLevel))
            .sum()
    }

    pub fn committed_word_size(&self) -> usize {
        self.lists.iter().map(|l| l.committed_word_size()).sum()
    }
}

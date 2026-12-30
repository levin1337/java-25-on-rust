/*
 * Port of OpenJDK 25 HotSpot metaspace::Metachunk
 * (share/memory/metaspace/metachunk.hpp / metachunk.cpp)
 *
 * A Metachunk header describes a contiguous power-of-2 region of Metaspace
 * memory (1 KB .. 16 MB) managed by the binary buddy allocator.
 */

use crate::share::memory::allocation::{align_up, is_aligned, MetaWord};
use crate::share::memory::metaspace::chunklevel::{
    byte_size_for_level, word_size_for_level, ChunkLevel, HIGHEST_CHUNK_LEVEL, ROOT_CHUNK_LEVEL,
};
use crate::share::memory::metaspace::metaspaceSettings::Settings;

/// Lifecycle state of a `Metachunk` header (HotSpot `Metachunk::State`).
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MetachunkState {
    #[default]
    Free = 0,
    InUse = 1,
    Dead = 2,
}

/// Chunk header decoupled from its Metaspace payload (HotSpot `metaspace::Metachunk`).
#[derive(Debug)]
pub struct Metachunk {
    base: *mut MetaWord,
    used_words: usize,
    committed_words: usize,
    level: ChunkLevel,
    state: MetachunkState,
    /// Opaque back-pointer to owning `VirtualSpaceNode` (or null for standalone chunks).
    vsnode: *mut u8,

    // Doubly-linked list links for Arena / FreeChunkList / ChunkHeaderPool
    pub prev: *mut Metachunk,
    pub next: *mut Metachunk,

    // Doubly-linked list links in virtual address order for buddy split/merge
    pub prev_in_vs: *mut Metachunk,
    pub next_in_vs: *mut Metachunk,
}

unsafe impl Send for Metachunk {}

impl Default for Metachunk {
    fn default() -> Self {
        Self::new()
    }
}

impl Metachunk {
    pub const fn new() -> Self {
        Self {
            base: std::ptr::null_mut(),
            used_words: 0,
            committed_words: 0,
            level: ROOT_CHUNK_LEVEL,
            state: MetachunkState::Free,
            vsnode: std::ptr::null_mut(),
            prev: std::ptr::null_mut(),
            next: std::ptr::null_mut(),
            prev_in_vs: std::ptr::null_mut(),
            next_in_vs: std::ptr::null_mut(),
        }
    }

    pub fn clear(&mut self) {
        *self = Self::new();
    }

    pub fn initialize(&mut self, base: *mut MetaWord, level: ChunkLevel, vsnode: *mut u8) {
        self.base = base;
        self.used_words = 0;
        self.committed_words = 0;
        self.level = level;
        self.state = MetachunkState::Free;
        self.vsnode = vsnode;
        self.prev = std::ptr::null_mut();
        self.next = std::ptr::null_mut();
        self.prev_in_vs = std::ptr::null_mut();
        self.next_in_vs = std::ptr::null_mut();
    }

    #[inline]
    pub const fn base(&self) -> *mut MetaWord {
        self.base
    }

    #[inline]
    pub fn set_base(&mut self, base: *mut MetaWord) {
        self.base = base;
    }

    #[inline]
    pub const fn level(&self) -> ChunkLevel {
        self.level
    }

    #[inline]
    pub fn inc_level(&mut self) {
        self.level += 1;
    }

    #[inline]
    pub fn dec_level(&mut self) {
        self.level -= 1;
    }

    #[inline]
    pub const fn word_size(&self) -> usize {
        word_size_for_level(self.level)
    }

    #[inline]
    pub const fn byte_size(&self) -> usize {
        byte_size_for_level(self.level)
    }

    #[inline]
    pub fn top(&self) -> *mut MetaWord {
        self.base.wrapping_add(self.used_words)
    }

    #[inline]
    pub fn end(&self) -> *mut MetaWord {
        self.base.wrapping_add(self.word_size())
    }

    #[inline]
    pub fn committed_top(&self) -> *mut MetaWord {
        self.base.wrapping_add(self.committed_words)
    }

    #[inline]
    pub const fn used_words(&self) -> usize {
        self.used_words
    }

    #[inline]
    pub const fn committed_words(&self) -> usize {
        self.committed_words
    }

    #[inline]
    pub fn set_committed_words(&mut self, words: usize) {
        debug_assert!(words <= self.word_size());
        self.committed_words = words;
    }

    #[inline]
    pub const fn free_words(&self) -> usize {
        self.word_size().saturating_sub(self.used_words)
    }

    #[inline]
    pub const fn free_below_committed_words(&self) -> usize {
        self.committed_words.saturating_sub(self.used_words)
    }

    #[inline]
    pub const fn is_fully_committed(&self) -> bool {
        self.committed_words == self.word_size()
    }

    #[inline]
    pub const fn is_fully_uncommitted(&self) -> bool {
        self.committed_words == 0
    }

    #[inline]
    pub const fn is_root_chunk(&self) -> bool {
        self.level == ROOT_CHUNK_LEVEL
    }

    #[inline]
    pub const fn is_leaf_chunk(&self) -> bool {
        self.level == HIGHEST_CHUNK_LEVEL
    }

    /// True if this chunk is the left (leader) half of its buddy pair.
    #[inline]
    pub fn is_leader(&self) -> bool {
        if self.is_root_chunk() {
            return true;
        }
        let parent_bytes = byte_size_for_level(self.level - 1);
        is_aligned(self.base as usize, parent_bytes)
    }

    #[inline]
    pub const fn state(&self) -> MetachunkState {
        self.state
    }

    #[inline]
    pub const fn is_free(&self) -> bool {
        matches!(self.state, MetachunkState::Free)
    }

    #[inline]
    pub const fn is_in_use(&self) -> bool {
        matches!(self.state, MetachunkState::InUse)
    }

    #[inline]
    pub const fn is_dead(&self) -> bool {
        matches!(self.state, MetachunkState::Dead)
    }

    #[inline]
    pub fn set_free(&mut self) {
        self.state = MetachunkState::Free;
    }

    #[inline]
    pub fn set_in_use(&mut self) {
        self.state = MetachunkState::InUse;
    }

    #[inline]
    pub fn set_dead(&mut self) {
        self.state = MetachunkState::Dead;
        self.base = std::ptr::null_mut();
        self.used_words = 0;
        self.committed_words = 0;
    }

    #[inline]
    pub const fn vsnode(&self) -> *mut u8 {
        self.vsnode
    }

    #[inline]
    pub fn set_vsnode(&mut self, vsnode: *mut u8) {
        self.vsnode = vsnode;
    }

    #[inline]
    pub fn reset_used_words(&mut self) {
        self.used_words = 0;
    }

    /// Bump-allocates `request_word_size` words from the committed region.
    /// Returns null if insufficient committed free space remains.
    pub fn allocate(&mut self, request_word_size: usize) -> *mut MetaWord {
        if self.free_below_committed_words() < request_word_size {
            return std::ptr::null_mut();
        }
        let p = self.top();
        self.used_words += request_word_size;
        p
    }

    /// Ensures at least `new_committed_words` are marked committed (capped at `word_size()`).
    /// Rounds up to commit granule boundaries for chunks >= 1 granule.
    pub fn ensure_committed_local(&mut self, new_committed_words: usize) -> usize {
        let target = new_committed_words.min(self.word_size());
        if target <= self.committed_words {
            return 0;
        }
        let granule = Settings::commit_granule_words();
        let aligned = if self.word_size() >= granule {
            align_up(target, granule).min(self.word_size())
        } else {
            self.word_size()
        };
        let delta = aligned.saturating_sub(self.committed_words);
        self.committed_words = aligned;
        delta
    }

    /// Marks the entire chunk as uncommitted locally and returns how many words were uncommitted.
    pub fn uncommit_local(&mut self) -> usize {
        debug_assert_eq!(self.used_words, 0, "cannot uncommit used chunk");
        let prev = self.committed_words;
        self.committed_words = 0;
        prev
    }

    #[inline]
    pub fn contains(&self, p: *const MetaWord) -> bool {
        let addr = p as usize;
        !self.base.is_null()
            && addr >= (self.base as usize)
            && addr < (self.end() as usize)
    }
}

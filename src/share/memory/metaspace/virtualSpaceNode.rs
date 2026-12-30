/*
 * Port of OpenJDK 25 HotSpot metaspace::VirtualSpaceNode
 * (share/memory/metaspace/virtualSpaceNode.hpp / virtualSpaceNode.cpp)
 *
 * Represents one contiguous reserved address-space node in a `VirtualSpaceList`,
 * owning its `ReservedSpace`, `CommitMask`, and `RootChunkAreaLUT`.
 */

use crate::share::memory::allocation::{
    align_down, align_up, BYTES_PER_WORD, MemTag, MetaWord,
};
use crate::share::memory::metaspace::chunklevel::{ChunkLevel, MAX_CHUNK_BYTE_SIZE, MAX_CHUNK_WORD_SIZE};
use crate::share::memory::metaspace::commitLimiter::CommitLimiter;
use crate::share::memory::metaspace::commitMask::CommitMask;
use crate::share::memory::metaspace::freeChunkList::FreeChunkListVector;
use crate::share::memory::metaspace::internalStats::InternalStats;
use crate::share::memory::metaspace::metachunk::Metachunk;
use crate::share::memory::metaspace::metaspaceSettings::Settings;
use crate::share::memory::metaspace::rootChunkArea::RootChunkAreaLUT;
use crate::share::memory::reservedSpace::ReservedSpace;

/// A contiguous virtual memory reservation backing Elastic Metaspace chunks
/// (HotSpot `metaspace::VirtualSpaceNode`).
pub struct VirtualSpaceNode {
    rs: ReservedSpace,
    base: *mut MetaWord,
    word_size: usize,
    used_areas: usize,
    commit_mask: CommitMask,
    root_chunk_areas: RootChunkAreaLUT,
}

unsafe impl Send for VirtualSpaceNode {}

impl VirtualSpaceNode {
    /// Creates a new `VirtualSpaceNode` by reserving `word_size` MetaWords
    /// (must be a non-zero multiple of `MAX_CHUNK_WORD_SIZE`).
    pub fn create_node(word_size: usize) -> Option<Box<Self>> {
        let aligned_words = align_up(word_size.max(MAX_CHUNK_WORD_SIZE), MAX_CHUNK_WORD_SIZE);
        let byte_size = aligned_words * BYTES_PER_WORD;
        let rs = ReservedSpace::reserve(
            byte_size,
            MAX_CHUNK_BYTE_SIZE,
            Settings::commit_granule_bytes(),
            false,
            MemTag::mtMetaspace,
        );
        if !rs.is_reserved() {
            return None;
        }
        Some(Self::from_reserved_space(rs))
    }

    /// Wraps an already-reserved `ReservedSpace` into a `VirtualSpaceNode`.
    pub fn from_reserved_space(rs: ReservedSpace) -> Box<Self> {
        let base = rs.base() as *mut MetaWord;
        let word_size = align_down(rs.size() / BYTES_PER_WORD, MAX_CHUNK_WORD_SIZE);
        assert!(word_size >= MAX_CHUNK_WORD_SIZE, "ReservedSpace smaller than 1 root chunk");
        let commit_mask = CommitMask::new(base, word_size);
        let root_chunk_areas = RootChunkAreaLUT::new(base, word_size);
        InternalStats::inc_num_vsnodes_births();
        Box::new(Self {
            rs,
            base,
            word_size,
            used_areas: 0,
            commit_mask,
            root_chunk_areas,
        })
    }

    #[inline]
    pub const fn base(&self) -> *mut MetaWord {
        self.base
    }

    #[inline]
    pub const fn word_size(&self) -> usize {
        self.word_size
    }

    #[inline]
    pub fn end(&self) -> *mut MetaWord {
        self.base.wrapping_add(self.word_size)
    }

    #[inline]
    pub fn used_words(&self) -> usize {
        self.used_areas * MAX_CHUNK_WORD_SIZE
    }

    #[inline]
    pub fn committed_words(&self) -> usize {
        self.commit_mask.get_committed_size()
    }

    #[inline]
    pub fn contains(&self, p: *const MetaWord) -> bool {
        let addr = p as usize;
        addr >= (self.base as usize) && addr < (self.end() as usize)
    }

    #[inline]
    pub fn can_allocate_root_chunk(&self) -> bool {
        self.used_areas < self.root_chunk_areas.num_areas()
    }

    /// Allocates the next unused root chunk from this node, or returns null if full.
    pub fn allocate_root_chunk(&mut self) -> *mut Metachunk {
        if !self.can_allocate_root_chunk() {
            return std::ptr::null_mut();
        }
        let self_ptr = self as *mut VirtualSpaceNode as *mut u8;
        let idx = self.used_areas;
        self.used_areas += 1;
        self.root_chunk_areas
            .get_area_by_index_mut(idx)
            .alloc_root_chunk(self_ptr)
    }

    /// Ensures `[p, p + word_size)` is committed in the `CommitMask`, respecting `limiter`.
    /// Returns `true` on success, `false` if commit limit would be exceeded.
    pub fn ensure_range_is_committed(
        &mut self,
        p: *const MetaWord,
        word_size: usize,
        limiter: &CommitLimiter,
    ) -> bool {
        if word_size == 0 {
            return true;
        }
        let granule = Settings::commit_granule_words();
        let off = ((p as usize) - (self.base as usize)) / BYTES_PER_WORD;
        let start_off = align_down(off, granule);
        let end_off = align_up(off + word_size, granule).min(self.word_size);
        let range_words = end_off - start_off;
        let range_start = self.base.wrapping_add(start_off);

        let already = self
            .commit_mask
            .get_committed_size_in_range(range_start, range_words);
        let to_commit = range_words.saturating_sub(already);
        if to_commit == 0 {
            return true;
        }
        if to_commit > limiter.possible_expansion_words() {
            return false;
        }
        self.commit_mask
            .mark_range_as_committed(range_start, range_words);
        limiter.increase_committed(to_commit);
        InternalStats::inc_num_space_committed();
        true
    }

    /// Uncommits `[p, p + word_size)` if granule-aligned, updating `limiter`.
    pub fn uncommit_range(
        &mut self,
        p: *const MetaWord,
        word_size: usize,
        limiter: &CommitLimiter,
    ) {
        let granule = Settings::commit_granule_words();
        if word_size < granule {
            return;
        }
        let off = ((p as usize) - (self.base as usize)) / BYTES_PER_WORD;
        let start_off = align_up(off, granule);
        let end_off = align_down(off + word_size, granule);
        if end_off <= start_off {
            return;
        }
        let range_words = end_off - start_off;
        let range_start = self.base.wrapping_add(start_off);
        let already_uncommitted = self
            .commit_mask
            .mark_range_as_uncommitted(range_start, range_words);
        let newly_uncommitted = range_words.saturating_sub(already_uncommitted);
        if newly_uncommitted > 0 {
            limiter.decrease_committed(newly_uncommitted);
            InternalStats::inc_num_space_uncommitted();
        }
    }

    /// Splits chunk `c` down to `target_level` via its owning `RootChunkArea`.
    ///
    /// # Safety
    /// `c` must belong to this `VirtualSpaceNode`.
    pub unsafe fn split(
        &mut self,
        target_level: ChunkLevel,
        c: *mut Metachunk,
        freelist: &mut FreeChunkListVector,
    ) {
        unsafe {
            let area = self.root_chunk_areas.get_area_by_address_mut((*c).base());
            area.split(target_level, c, freelist);
        }
    }

    /// Merges chunk `c` with its free buddies via its owning `RootChunkArea`.
    ///
    /// # Safety
    /// `c` must belong to this `VirtualSpaceNode`.
    pub unsafe fn merge(
        &mut self,
        c: *mut Metachunk,
        freelist: &mut FreeChunkListVector,
    ) -> *mut Metachunk {
        unsafe {
            let area = self.root_chunk_areas.get_area_by_address_mut((*c).base());
            area.merge(c, freelist)
        }
    }

    /// Attempts in-place enlargement of `c` via its owning `RootChunkArea`.
    ///
    /// # Safety
    /// `c` must belong to this `VirtualSpaceNode`.
    pub unsafe fn attempt_enlarge_chunk(
        &mut self,
        c: *mut Metachunk,
        freelist: &mut FreeChunkListVector,
    ) -> bool {
        unsafe {
            let area = self.root_chunk_areas.get_area_by_address_mut((*c).base());
            area.attempt_enlarge_chunk(c, freelist)
        }
    }

    /// Returns `true` if every root chunk area in this node is completely free.
    pub fn is_completely_free(&self) -> bool {
        for i in 0..self.root_chunk_areas.num_areas() {
            if !self.root_chunk_areas.get_area_by_index(i).is_free() {
                return false;
            }
        }
        true
    }
}

impl Drop for VirtualSpaceNode {
    fn drop(&mut self) {
        self.root_chunk_areas.free_all_headers();
        self.rs.release();
        InternalStats::inc_num_vsnodes_deaths();
    }
}

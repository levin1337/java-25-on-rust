/*
 * Port of OpenJDK 25 HotSpot ReservedSpace / ReservedHeapSpace / ReservedCodeSpace
 * (share/memory/reservedSpace.hpp / reservedSpace.cpp)
 *
 * Represents a contiguous reserved address space range with explicit alignment,
 * page size, executable/special flags, and partition helpers (`first_part`, `last_part`).
 */

use crate::share::memory::allocation::{
    align_up, is_aligned, os_calloc_aligned, os_free_aligned, vm_allocation_granularity,
    vm_page_size, AllocFailStrategy, MemTag,
};
use std::ptr::NonNull;

/// A reserved contiguous region of virtual address space (HotSpot `ReservedSpace`).
#[derive(Clone, Copy, Debug)]
pub struct ReservedSpace {
    base: *mut u8,
    size: usize,
    noaccess_prefix: usize,
    alignment: usize,
    page_size: usize,
    special: bool,
    executable: bool,
    /// True if this `ReservedSpace` owns the backing allocation (false for sub-views).
    owned: bool,
}

unsafe impl Send for ReservedSpace {}
unsafe impl Sync for ReservedSpace {}

impl Default for ReservedSpace {
    fn default() -> Self {
        Self::empty()
    }
}

impl ReservedSpace {
    #[inline]
    pub const fn empty() -> Self {
        Self {
            base: std::ptr::null_mut(),
            size: 0,
            noaccess_prefix: 0,
            alignment: 0,
            page_size: 0,
            special: false,
            executable: false,
            owned: false,
        }
    }

    /// Creates a `ReservedSpace` descriptor over an existing memory range.
    #[inline]
    pub const fn from_raw(
        base: *mut u8,
        size: usize,
        page_size: usize,
        alignment: usize,
        special: bool,
        executable: bool,
        owned: bool,
    ) -> Self {
        Self {
            base,
            size,
            noaccess_prefix: 0,
            alignment,
            page_size,
            special,
            executable,
            owned,
        }
    }

    /// Reserves a new backing region of `size` bytes aligned to `alignment`.
    pub fn reserve(
        size: usize,
        alignment: usize,
        page_size: usize,
        executable: bool,
        mem_tag: MemTag,
    ) -> Self {
        let page_size = if page_size == 0 { vm_page_size() } else { page_size };
        let alignment = alignment
            .max(page_size)
            .max(vm_allocation_granularity())
            .next_power_of_two();
        let aligned_size = align_up(size, page_size);
        if aligned_size == 0 {
            return Self::empty();
        }
        match os_calloc_aligned(aligned_size, alignment, mem_tag, AllocFailStrategy::ReturnNull) {
            Some(nn) => Self {
                base: nn.as_ptr(),
                size: aligned_size,
                noaccess_prefix: 0,
                alignment,
                page_size,
                special: false,
                executable,
                owned: true,
            },
            None => Self::empty(),
        }
    }

    #[inline]
    pub const fn is_reserved(&self) -> bool {
        !self.base.is_null() && self.size > 0
    }

    #[inline]
    pub const fn base(&self) -> *mut u8 {
        self.base
    }

    #[inline]
    pub fn end(&self) -> *mut u8 {
        self.base.wrapping_add(self.size)
    }

    #[inline]
    pub const fn size(&self) -> usize {
        self.size
    }

    #[inline]
    pub const fn alignment(&self) -> usize {
        self.alignment
    }

    #[inline]
    pub const fn page_size(&self) -> usize {
        self.page_size
    }

    #[inline]
    pub const fn special(&self) -> bool {
        self.special
    }

    #[inline]
    pub const fn executable(&self) -> bool {
        self.executable
    }

    #[inline]
    pub const fn noaccess_prefix(&self) -> usize {
        self.noaccess_prefix
    }

    #[inline]
    pub fn set_noaccess_prefix(&mut self, prefix: usize) {
        self.noaccess_prefix = prefix;
    }

    #[inline]
    pub fn contains(&self, addr: *const u8) -> bool {
        let a = addr as usize;
        self.is_reserved() && a >= (self.base as usize) && a < (self.end() as usize)
    }

    /// Returns a non-owning sub-space covering the first `partition_size` bytes.
    pub fn first_part(&self, partition_size: usize, split: bool) -> ReservedSpace {
        assert!(partition_size <= self.size, "first_part: partition_size > size");
        assert!(
            self.page_size == 0 || is_aligned(partition_size, self.page_size),
            "first_part: partition_size not page-aligned"
        );
        let _ = split;
        ReservedSpace {
            base: self.base,
            size: partition_size,
            noaccess_prefix: self.noaccess_prefix,
            alignment: self.alignment,
            page_size: self.page_size,
            special: self.special,
            executable: self.executable,
            owned: false,
        }
    }

    /// Returns a non-owning sub-space covering `[partition_size, size)`.
    pub fn last_part(&self, partition_size: usize) -> ReservedSpace {
        assert!(partition_size <= self.size, "last_part: partition_size > size");
        ReservedSpace {
            base: self.base.wrapping_add(partition_size),
            size: self.size - partition_size,
            noaccess_prefix: 0,
            alignment: self.alignment,
            page_size: self.page_size,
            special: self.special,
            executable: self.executable,
            owned: false,
        }
    }

    /// Releases the underlying reservation if owned.
    pub fn release(&mut self) {
        if self.owned && !self.base.is_null() && self.size > 0 {
            if let Some(nn) = NonNull::new(self.base) {
                unsafe {
                    os_free_aligned(nn, self.size, self.alignment.max(vm_page_size()));
                }
            }
        }
        *self = Self::empty();
    }
}

/// Reserved space specialized for the Java object heap (HotSpot `ReservedHeapSpace`).
#[derive(Clone, Copy, Debug, Default)]
pub struct ReservedHeapSpace {
    space: ReservedSpace,
}

impl ReservedHeapSpace {
    pub fn new(space: ReservedSpace, noaccess_prefix: usize) -> Self {
        let mut s = space;
        s.set_noaccess_prefix(noaccess_prefix);
        Self { space: s }
    }

    #[inline]
    pub const fn as_reserved_space(&self) -> &ReservedSpace {
        &self.space
    }

    #[inline]
    pub fn as_reserved_space_mut(&mut self) -> &mut ReservedSpace {
        &mut self.space
    }

    #[inline]
    pub const fn is_reserved(&self) -> bool {
        self.space.is_reserved()
    }

    #[inline]
    pub const fn base(&self) -> *mut u8 {
        self.space.base()
    }

    #[inline]
    pub const fn size(&self) -> usize {
        self.space.size()
    }

    #[inline]
    pub const fn noaccess_prefix(&self) -> usize {
        self.space.noaccess_prefix()
    }

    #[inline]
    pub fn compressed_oop_base(&self) -> *mut u8 {
        self.space.base().wrapping_sub(self.space.noaccess_prefix())
    }

    pub fn release(&mut self) {
        self.space.release();
    }
}

/// Reserved space specialized for the JIT CodeCache (HotSpot `ReservedCodeSpace`).
#[derive(Clone, Copy, Debug, Default)]
pub struct ReservedCodeSpace {
    space: ReservedSpace,
}

impl ReservedCodeSpace {
    pub fn new(space: ReservedSpace) -> Self {
        Self { space }
    }

    #[inline]
    pub const fn as_reserved_space(&self) -> &ReservedSpace {
        &self.space
    }

    #[inline]
    pub fn as_reserved_space_mut(&mut self) -> &mut ReservedSpace {
        &mut self.space
    }

    #[inline]
    pub const fn is_reserved(&self) -> bool {
        self.space.is_reserved()
    }

    #[inline]
    pub const fn base(&self) -> *mut u8 {
        self.space.base()
    }

    #[inline]
    pub const fn size(&self) -> usize {
        self.space.size()
    }

    #[inline]
    pub const fn executable(&self) -> bool {
        self.space.executable()
    }

    pub fn release(&mut self) {
        self.space.release();
    }
}

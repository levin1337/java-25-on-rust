/*
 * Port of OpenJDK 25 HotSpot MemoryReserver / HeapReserver / CodeReserver
 * (share/memory/memoryReserver.hpp / memoryReserver.cpp)
 *
 * Centralizes aligned virtual address-space reservation for the Java heap,
 * JIT CodeCache, and general VM subsystems (Metaspace, card tables, etc.).
 */

use crate::share::memory::allocation::{
    align_up, vm_allocation_granularity, vm_page_size, MemTag,
};
use crate::share::memory::reservedSpace::{ReservedCodeSpace, ReservedHeapSpace, ReservedSpace};

/// Generic virtual memory reserver (HotSpot `MemoryReserver`).
pub struct MemoryReserver;

impl MemoryReserver {
    /// Reserves a `ReservedSpace` of `size` bytes with given `alignment` and `page_size`.
    pub fn reserve(
        size: usize,
        alignment: usize,
        page_size: usize,
        mem_tag: MemTag,
        executable: bool,
    ) -> ReservedSpace {
        ReservedSpace::reserve(size, alignment, page_size, executable, mem_tag)
    }

    /// Reserves a `ReservedSpace` with default OS granularity and non-executable pages.
    pub fn reserve_default(size: usize, mem_tag: MemTag) -> ReservedSpace {
        let page = vm_page_size();
        let align = vm_allocation_granularity();
        Self::reserve(align_up(size, page), align, page, mem_tag, false)
    }

    /// Releases a `ReservedSpace`.
    pub fn release(space: &mut ReservedSpace) {
        space.release();
    }
}

/// Java heap address space reserver (HotSpot `HeapReserver`).
pub struct HeapReserver;

impl HeapReserver {
    pub fn reserve(size: usize, alignment: usize, page_size: usize) -> ReservedHeapSpace {
        let rs = MemoryReserver::reserve(size, alignment, page_size, MemTag::mtJavaHeap, false);
        ReservedHeapSpace::new(rs, 0)
    }

    pub fn reserve_with_noaccess_prefix(
        size: usize,
        alignment: usize,
        page_size: usize,
        noaccess_prefix: usize,
    ) -> ReservedHeapSpace {
        let rs = MemoryReserver::reserve(size, alignment, page_size, MemTag::mtJavaHeap, false);
        ReservedHeapSpace::new(rs, noaccess_prefix)
    }
}

/// JIT CodeCache address space reserver (HotSpot `CodeReserver`).
pub struct CodeReserver;

impl CodeReserver {
    pub fn reserve(size: usize, alignment: usize, page_size: usize) -> ReservedCodeSpace {
        let rs = MemoryReserver::reserve(size, alignment, page_size, MemTag::mtCode, true);
        ReservedCodeSpace::new(rs)
    }
}

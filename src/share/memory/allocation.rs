/*
 * Port of OpenJDK 25 HotSpot memory allocation primitives
 * (share/memory/allocation.hpp / allocation.cpp / allocation.inline.hpp)
 *
 * Defines HeapWord, MetaWord, MemTag (NMT categories), AllocFailStrategy,
 * alignment utilities, zap/guard byte patterns, and C-heap allocation helpers.
 */

use std::alloc::{self, Layout};
use std::ptr::NonNull;

/// Machine word size in bytes (8 on 64-bit, 4 on 32-bit).
pub const BYTES_PER_WORD: usize = std::mem::size_of::<usize>();

/// Log2 of `BYTES_PER_WORD`.
pub const LOG_BYTES_PER_WORD: usize = BYTES_PER_WORD.trailing_zeros() as usize;

/// Byte alignment for 64-bit long values (HotSpot `BytesPerLong`).
pub const BYTES_PER_LONG: usize = 8;

/// Kilobyte, Megabyte, Gigabyte constants matching HotSpot `K`, `M`, `G`.
pub const K: usize = 1024;
pub const M: usize = K * K;
pub const G: usize = K * M;

/// HotSpot zap/guard byte patterns (from `globalDefinitions.hpp`).
pub const BAD_RESOURCE_VALUE: u8 = 0xAB;
pub const UNINIT_BLOCK_PAD: u8 = 0xF1;
pub const FREE_BLOCK_PAD: u8 = 0xBA;
pub const BAD_HEAP_WORD_VAL: usize = 0xBAAD_BABE_BAAD_BABE_u64 as usize;

/// A single word in the Java heap (HotSpot `HeapWord`).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HeapWord(pub usize);

/// A single word in Metaspace (HotSpot `MetaWord`).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MetaWord(pub usize);

/// Native Memory Tracking (NMT) memory category tags (HotSpot `MemTag`).
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MemTag {
    mtJavaHeap = 0,
    mtClass = 1,
    mtThread = 2,
    mtThreadStack = 3,
    mtCode = 4,
    mtGC = 5,
    mtGCCardSet = 6,
    mtCompiler = 7,
    mtJVMCI = 8,
    mtInternal = 9,
    mtOther = 10,
    mtSymbol = 11,
    mtNMT = 12,
    mtClassShared = 13,
    mtChunk = 14,
    mtTest = 15,
    mtTracing = 16,
    mtLogging = 17,
    mtStatistics = 18,
    mtArguments = 19,
    mtModule = 20,
    mtSafepoint = 21,
    mtSynchronizer = 22,
    mtServiceability = 23,
    mtMetaspace = 24,
    mtStringDedup = 25,
    mtObjectMonitor = 26,
    #[default]
    mtNone = 27,
}

impl MemTag {
    pub const COUNT: usize = 28;

    pub const fn name(self) -> &'static str {
        match self {
            Self::mtJavaHeap => "Java Heap",
            Self::mtClass => "Class",
            Self::mtThread => "Thread",
            Self::mtThreadStack => "Thread Stack",
            Self::mtCode => "Code",
            Self::mtGC => "GC",
            Self::mtGCCardSet => "GCCardSet",
            Self::mtCompiler => "Compiler",
            Self::mtJVMCI => "JVMCI",
            Self::mtInternal => "Internal",
            Self::mtOther => "Other",
            Self::mtSymbol => "Symbol",
            Self::mtNMT => "Native Memory Tracking",
            Self::mtClassShared => "Shared class space",
            Self::mtChunk => "Arena Chunk",
            Self::mtTest => "Test",
            Self::mtTracing => "Tracing",
            Self::mtLogging => "Logging",
            Self::mtStatistics => "Statistics",
            Self::mtArguments => "Arguments",
            Self::mtModule => "Module",
            Self::mtSafepoint => "Safepoint",
            Self::mtSynchronizer => "Synchronizer",
            Self::mtServiceability => "Serviceability",
            Self::mtMetaspace => "Metaspace",
            Self::mtStringDedup => "String Deduplication",
            Self::mtObjectMonitor => "Object Monitors",
            Self::mtNone => "Unknown",
        }
    }
}

/// Strategy on allocation failure (HotSpot `AllocFailStrategy::AllocFailEnum`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AllocFailStrategy {
    #[default]
    ExitOom,
    ReturnNull,
}

pub type AllocFailType = AllocFailStrategy;

/// Marker traits corresponding to HotSpot's allocation base classes.
pub trait CHeapObj {}
pub trait StackObj {}
pub trait ResourceObj {}
pub trait MetaspaceObj {}

/// Align `size` up to a power-of-two `alignment`.
#[inline]
pub const fn align_up(size: usize, alignment: usize) -> usize {
    debug_assert!(alignment.is_power_of_two());
    let mask = alignment - 1;
    (size + mask) & !mask
}

/// Align `size` down to a power-of-two `alignment`.
#[inline]
pub const fn align_down(size: usize, alignment: usize) -> usize {
    debug_assert!(alignment.is_power_of_two());
    size & !(alignment - 1)
}

/// Returns `true` if `value` is aligned to power-of-two `alignment`.
#[inline]
pub const fn is_aligned(value: usize, alignment: usize) -> bool {
    debug_assert!(alignment.is_power_of_two());
    (value & (alignment - 1)) == 0
}

/// Pointer difference in units of `T` (`left >= right`).
#[inline]
pub fn pointer_delta<T>(left: *const T, right: *const T) -> usize {
    debug_assert!(left as usize >= right as usize);
    let byte_diff = (left as usize) - (right as usize);
    let elem = std::mem::size_of::<T>();
    debug_assert!(elem > 0 && byte_diff % elem == 0);
    byte_diff / elem
}

/// Pointer difference in bytes (`left >= right`).
#[inline]
pub fn pointer_delta_bytes(left: *const u8, right: *const u8) -> usize {
    debug_assert!(left as usize >= right as usize);
    (left as usize) - (right as usize)
}

/// Allocate `size` bytes with `align` alignment from the global C/Rust allocator.
/// Returns `None` on zero size, invalid layout, or OOM when `ReturnNull` is selected.
pub fn os_malloc_aligned(
    size: usize,
    align: usize,
    _tag: MemTag,
    failmode: AllocFailType,
) -> Option<NonNull<u8>> {
    let alloc_size = size.max(1);
    let align = align.max(std::mem::align_of::<usize>()).next_power_of_two();
    let layout = match Layout::from_size_align(alloc_size, align) {
        Ok(l) => l,
        Err(_) => match failmode {
            AllocFailStrategy::ReturnNull => return None,
            AllocFailStrategy::ExitOom => panic!("os_malloc_aligned: invalid layout ({alloc_size}, {align})"),
        },
    };
    let ptr = unsafe { alloc::alloc(layout) };
    match NonNull::new(ptr) {
        Some(nn) => Some(nn),
        None => match failmode {
            AllocFailStrategy::ReturnNull => None,
            AllocFailStrategy::ExitOom => alloc::handle_alloc_error(layout),
        },
    }
}

/// Allocate `size` zeroed bytes with `align` alignment.
pub fn os_calloc_aligned(
    size: usize,
    align: usize,
    _tag: MemTag,
    failmode: AllocFailType,
) -> Option<NonNull<u8>> {
    let alloc_size = size.max(1);
    let align = align.max(std::mem::align_of::<usize>()).next_power_of_two();
    let layout = match Layout::from_size_align(alloc_size, align) {
        Ok(l) => l,
        Err(_) => match failmode {
            AllocFailStrategy::ReturnNull => return None,
            AllocFailStrategy::ExitOom => panic!("os_calloc_aligned: invalid layout ({alloc_size}, {align})"),
        },
    };
    let ptr = unsafe { alloc::alloc_zeroed(layout) };
    match NonNull::new(ptr) {
        Some(nn) => Some(nn),
        None => match failmode {
            AllocFailStrategy::ReturnNull => None,
            AllocFailStrategy::ExitOom => alloc::handle_alloc_error(layout),
        },
    }
}

/// Free memory previously allocated by `os_malloc_aligned` / `os_calloc_aligned`.
///
/// # Safety
/// `ptr` must have been allocated with the same `size` and `align`.
pub unsafe fn os_free_aligned(ptr: NonNull<u8>, size: usize, align: usize) {
    let alloc_size = size.max(1);
    let align = align.max(std::mem::align_of::<usize>()).next_power_of_two();
    if let Ok(layout) = Layout::from_size_align(alloc_size, align) {
        unsafe { alloc::dealloc(ptr.as_ptr(), layout) };
    }
}

/// OS allocation granularity / page size helper (defaults to 4KB).
#[inline]
pub const fn vm_page_size() -> usize {
    4 * K
}

/// OS reservation granularity (64KB on Windows, 4KB on Unix).
#[inline]
pub const fn vm_allocation_granularity() -> usize {
    #[cfg(windows)]
    {
        64 * K
    }
    #[cfg(not(windows))]
    {
        4 * K
    }
}

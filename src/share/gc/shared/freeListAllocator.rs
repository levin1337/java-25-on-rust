/*
 * Port of OpenJDK 25 HotSpot gc/shared/freeListAllocator
 * (share/gc/shared/freeListAllocator.hpp / freeListAllocator.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/freeListAllocator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FreeListAllocator;

impl FreeListAllocator {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/freeListAllocator";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/zObjectAllocator
 * (share/gc/z/zObjectAllocator.hpp / zObjectAllocator.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zObjectAllocator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZObjectAllocator;

impl ZObjectAllocator {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zObjectAllocator";
}
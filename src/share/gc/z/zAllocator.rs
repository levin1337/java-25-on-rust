/*
 * Port of OpenJDK 25 HotSpot gc/z/zAllocator
 * (share/gc/z/zAllocator.hpp / zAllocator.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zAllocator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZAllocator;

impl ZAllocator {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zAllocator";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/zPageAllocator
 * (share/gc/z/zPageAllocator.hpp / zPageAllocator.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zPageAllocator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZPageAllocator;

impl ZPageAllocator {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zPageAllocator";
}
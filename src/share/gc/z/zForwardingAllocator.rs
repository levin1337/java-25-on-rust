/*
 * Port of OpenJDK 25 HotSpot gc/z/zForwardingAllocator
 * (share/gc/z/zForwardingAllocator.hpp / zForwardingAllocator.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zForwardingAllocator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZForwardingAllocator;

impl ZForwardingAllocator {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zForwardingAllocator";
}
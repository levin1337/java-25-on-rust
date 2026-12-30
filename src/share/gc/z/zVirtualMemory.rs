/*
 * Port of OpenJDK 25 HotSpot gc/z/zVirtualMemory
 * (share/gc/z/zVirtualMemory.hpp / zVirtualMemory.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zVirtualMemory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZVirtualMemory;

impl ZVirtualMemory {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zVirtualMemory";
}
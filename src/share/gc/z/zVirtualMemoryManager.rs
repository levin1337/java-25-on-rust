/*
 * Port of OpenJDK 25 HotSpot gc/z/zVirtualMemoryManager
 * (share/gc/z/zVirtualMemoryManager.hpp / zVirtualMemoryManager.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zVirtualMemoryManager.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZVirtualMemoryManager;

impl ZVirtualMemoryManager {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zVirtualMemoryManager";
}
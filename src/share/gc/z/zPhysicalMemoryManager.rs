/*
 * Port of OpenJDK 25 HotSpot gc/z/zPhysicalMemoryManager
 * (share/gc/z/zPhysicalMemoryManager.hpp / zPhysicalMemoryManager.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zPhysicalMemoryManager.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZPhysicalMemoryManager;

impl ZPhysicalMemoryManager {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zPhysicalMemoryManager";
}
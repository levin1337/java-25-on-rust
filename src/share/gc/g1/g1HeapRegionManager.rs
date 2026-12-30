/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1HeapRegionManager
 * (share/gc/g1/g1HeapRegionManager.hpp / g1HeapRegionManager.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1HeapRegionManager.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1HeapRegionManager;

impl G1HeapRegionManager {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1HeapRegionManager";
}
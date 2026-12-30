/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1HeapRegionBounds
 * (share/gc/g1/g1HeapRegionBounds.hpp / g1HeapRegionBounds.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1HeapRegionBounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1HeapRegionBounds;

impl G1HeapRegionBounds {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1HeapRegionBounds";
}
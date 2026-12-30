/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1HeapRegion
 * (share/gc/g1/g1HeapRegion.hpp / g1HeapRegion.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1HeapRegion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1HeapRegion;

impl G1HeapRegion {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1HeapRegion";
}
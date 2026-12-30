/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1HeapRegionSet
 * (share/gc/g1/g1HeapRegionSet.hpp / g1HeapRegionSet.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1HeapRegionSet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1HeapRegionSet;

impl G1HeapRegionSet {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1HeapRegionSet";
}
/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1HeapRegionType
 * (share/gc/g1/g1HeapRegionType.hpp / g1HeapRegionType.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1HeapRegionType.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1HeapRegionType;

impl G1HeapRegionType {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1HeapRegionType";
}
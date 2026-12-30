/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1HeapRegionAttr
 * (share/gc/g1/g1HeapRegionAttr.hpp / g1HeapRegionAttr.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1HeapRegionAttr.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1HeapRegionAttr;

impl G1HeapRegionAttr {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1HeapRegionAttr";
}
/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1FullGCHeapRegionAttr
 * (share/gc/g1/g1FullGCHeapRegionAttr.hpp / g1FullGCHeapRegionAttr.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1FullGCHeapRegionAttr.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1FullGCHeapRegionAttr;

impl G1FullGCHeapRegionAttr {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1FullGCHeapRegionAttr";
}
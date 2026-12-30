/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1HeapRegionTraceType
 * (share/gc/g1/g1HeapRegionTraceType.hpp / g1HeapRegionTraceType.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1HeapRegionTraceType.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1HeapRegionTraceType;

impl G1HeapRegionTraceType {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1HeapRegionTraceType";
}
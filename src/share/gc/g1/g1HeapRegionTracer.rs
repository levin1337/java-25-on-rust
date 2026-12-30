/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1HeapRegionTracer
 * (share/gc/g1/g1HeapRegionTracer.hpp / g1HeapRegionTracer.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1HeapRegionTracer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1HeapRegionTracer;

impl G1HeapRegionTracer {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1HeapRegionTracer";
}
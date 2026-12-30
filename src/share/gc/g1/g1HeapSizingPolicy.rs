/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1HeapSizingPolicy
 * (share/gc/g1/g1HeapSizingPolicy.hpp / g1HeapSizingPolicy.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1HeapSizingPolicy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1HeapSizingPolicy;

impl G1HeapSizingPolicy {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1HeapSizingPolicy";
}
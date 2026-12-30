/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1GCCounters
 * (share/gc/g1/g1GCCounters.hpp / g1GCCounters.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1GCCounters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1GCCounters;

impl G1GCCounters {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1GCCounters";
}
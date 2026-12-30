/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1GCPhaseTimes
 * (share/gc/g1/g1GCPhaseTimes.hpp / g1GCPhaseTimes.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1GCPhaseTimes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1GCPhaseTimes;

impl G1GCPhaseTimes {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1GCPhaseTimes";
}
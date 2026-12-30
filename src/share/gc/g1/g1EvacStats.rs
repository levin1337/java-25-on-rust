/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1EvacStats
 * (share/gc/g1/g1EvacStats.hpp / g1EvacStats.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1EvacStats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1EvacStats;

impl G1EvacStats {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1EvacStats";
}
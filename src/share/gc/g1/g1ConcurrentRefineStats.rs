/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1ConcurrentRefineStats
 * (share/gc/g1/g1ConcurrentRefineStats.hpp / g1ConcurrentRefineStats.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1ConcurrentRefineStats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1ConcurrentRefineStats;

impl G1ConcurrentRefineStats {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1ConcurrentRefineStats";
}
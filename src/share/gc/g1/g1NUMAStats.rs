/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1NUMAStats
 * (share/gc/g1/g1NUMAStats.hpp / g1NUMAStats.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1NUMAStats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1NUMAStats;

impl G1NUMAStats {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1NUMAStats";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shared/partialArrayTaskStats
 * (share/gc/shared/partialArrayTaskStats.hpp / partialArrayTaskStats.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/partialArrayTaskStats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PartialArrayTaskStats;

impl PartialArrayTaskStats {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/partialArrayTaskStats";
}
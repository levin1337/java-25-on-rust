/*
 * Port of OpenJDK 25 HotSpot gc/shared/collectorCounters
 * (share/gc/shared/collectorCounters.hpp / collectorCounters.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/collectorCounters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CollectorCounters;

impl CollectorCounters {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/collectorCounters";
}
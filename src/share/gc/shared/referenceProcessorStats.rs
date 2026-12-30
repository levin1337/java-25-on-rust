/*
 * Port of OpenJDK 25 HotSpot gc/shared/referenceProcessorStats
 * (share/gc/shared/referenceProcessorStats.hpp / referenceProcessorStats.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/referenceProcessorStats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReferenceProcessorStats;

impl ReferenceProcessorStats {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/referenceProcessorStats";
}
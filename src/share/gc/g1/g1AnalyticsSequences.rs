/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1AnalyticsSequences
 * (share/gc/g1/g1AnalyticsSequences.hpp / g1AnalyticsSequences.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1AnalyticsSequences.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1AnalyticsSequences;

impl G1AnalyticsSequences {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1AnalyticsSequences";
}
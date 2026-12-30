/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1GCParPhaseTimesTracker
 * (share/gc/g1/g1GCParPhaseTimesTracker.hpp / g1GCParPhaseTimesTracker.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1GCParPhaseTimesTracker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1GCParPhaseTimesTracker;

impl G1GCParPhaseTimesTracker {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1GCParPhaseTimesTracker";
}
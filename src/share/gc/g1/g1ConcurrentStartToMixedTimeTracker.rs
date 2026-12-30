/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1ConcurrentStartToMixedTimeTracker
 * (share/gc/g1/g1ConcurrentStartToMixedTimeTracker.hpp / g1ConcurrentStartToMixedTimeTracker.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1ConcurrentStartToMixedTimeTracker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1ConcurrentStartToMixedTimeTracker;

impl G1ConcurrentStartToMixedTimeTracker {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1ConcurrentStartToMixedTimeTracker";
}
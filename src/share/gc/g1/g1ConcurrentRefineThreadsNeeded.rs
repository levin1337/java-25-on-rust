/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1ConcurrentRefineThreadsNeeded
 * (share/gc/g1/g1ConcurrentRefineThreadsNeeded.hpp / g1ConcurrentRefineThreadsNeeded.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1ConcurrentRefineThreadsNeeded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1ConcurrentRefineThreadsNeeded;

impl G1ConcurrentRefineThreadsNeeded {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1ConcurrentRefineThreadsNeeded";
}
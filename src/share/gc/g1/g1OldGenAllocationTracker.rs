/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1OldGenAllocationTracker
 * (share/gc/g1/g1OldGenAllocationTracker.hpp / g1OldGenAllocationTracker.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1OldGenAllocationTracker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1OldGenAllocationTracker;

impl G1OldGenAllocationTracker {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1OldGenAllocationTracker";
}
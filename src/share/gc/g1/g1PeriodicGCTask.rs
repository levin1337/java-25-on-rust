/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1PeriodicGCTask
 * (share/gc/g1/g1PeriodicGCTask.hpp / g1PeriodicGCTask.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1PeriodicGCTask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1PeriodicGCTask;

impl G1PeriodicGCTask {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1PeriodicGCTask";
}
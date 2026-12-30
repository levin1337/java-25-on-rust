/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1UncommitRegionTask
 * (share/gc/g1/g1UncommitRegionTask.hpp / g1UncommitRegionTask.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1UncommitRegionTask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1UncommitRegionTask;

impl G1UncommitRegionTask {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1UncommitRegionTask";
}
/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1FullGCTask
 * (share/gc/g1/g1FullGCTask.hpp / g1FullGCTask.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1FullGCTask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1FullGCTask;

impl G1FullGCTask {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1FullGCTask";
}
/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1FullGCCompactTask
 * (share/gc/g1/g1FullGCCompactTask.hpp / g1FullGCCompactTask.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1FullGCCompactTask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1FullGCCompactTask;

impl G1FullGCCompactTask {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1FullGCCompactTask";
}
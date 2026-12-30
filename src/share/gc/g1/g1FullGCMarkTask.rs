/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1FullGCMarkTask
 * (share/gc/g1/g1FullGCMarkTask.hpp / g1FullGCMarkTask.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1FullGCMarkTask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1FullGCMarkTask;

impl G1FullGCMarkTask {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1FullGCMarkTask";
}
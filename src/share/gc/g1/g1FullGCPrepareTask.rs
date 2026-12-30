/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1FullGCPrepareTask
 * (share/gc/g1/g1FullGCPrepareTask.hpp / g1FullGCPrepareTask.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1FullGCPrepareTask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1FullGCPrepareTask;

impl G1FullGCPrepareTask {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1FullGCPrepareTask";
}
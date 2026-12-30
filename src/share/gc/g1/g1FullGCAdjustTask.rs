/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1FullGCAdjustTask
 * (share/gc/g1/g1FullGCAdjustTask.hpp / g1FullGCAdjustTask.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1FullGCAdjustTask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1FullGCAdjustTask;

impl G1FullGCAdjustTask {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1FullGCAdjustTask";
}
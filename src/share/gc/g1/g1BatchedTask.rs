/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1BatchedTask
 * (share/gc/g1/g1BatchedTask.hpp / g1BatchedTask.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1BatchedTask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1BatchedTask;

impl G1BatchedTask {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1BatchedTask";
}
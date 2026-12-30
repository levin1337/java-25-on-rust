/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1MonotonicArenaFreeMemoryTask
 * (share/gc/g1/g1MonotonicArenaFreeMemoryTask.hpp / g1MonotonicArenaFreeMemoryTask.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1MonotonicArenaFreeMemoryTask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1MonotonicArenaFreeMemoryTask;

impl G1MonotonicArenaFreeMemoryTask {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1MonotonicArenaFreeMemoryTask";
}
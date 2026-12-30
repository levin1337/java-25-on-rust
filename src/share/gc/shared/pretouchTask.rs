/*
 * Port of OpenJDK 25 HotSpot gc/shared/pretouchTask
 * (share/gc/shared/pretouchTask.hpp / pretouchTask.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/pretouchTask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PretouchTask;

impl PretouchTask {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/pretouchTask";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/zTask
 * (share/gc/z/zTask.hpp / zTask.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zTask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZTask;

impl ZTask {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zTask";
}
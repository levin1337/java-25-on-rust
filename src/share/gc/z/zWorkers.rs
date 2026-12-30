/*
 * Port of OpenJDK 25 HotSpot gc/z/zWorkers
 * (share/gc/z/zWorkers.hpp / zWorkers.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zWorkers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZWorkers;

impl ZWorkers {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zWorkers";
}
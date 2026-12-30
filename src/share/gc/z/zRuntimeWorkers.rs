/*
 * Port of OpenJDK 25 HotSpot gc/z/zRuntimeWorkers
 * (share/gc/z/zRuntimeWorkers.hpp / zRuntimeWorkers.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zRuntimeWorkers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZRuntimeWorkers;

impl ZRuntimeWorkers {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zRuntimeWorkers";
}
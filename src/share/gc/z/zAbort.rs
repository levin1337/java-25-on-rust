/*
 * Port of OpenJDK 25 HotSpot gc/z/zAbort
 * (share/gc/z/zAbort.hpp / zAbort.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zAbort.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZAbort;

impl ZAbort {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zAbort";
}
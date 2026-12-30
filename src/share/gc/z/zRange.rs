/*
 * Port of OpenJDK 25 HotSpot gc/z/zRange
 * (share/gc/z/zRange.hpp / zRange.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zRange.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZRange;

impl ZRange {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zRange";
}
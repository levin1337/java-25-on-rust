/*
 * Port of OpenJDK 25 HotSpot gc/z/zMark
 * (share/gc/z/zMark.hpp / zMark.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zMark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZMark;

impl ZMark {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zMark";
}
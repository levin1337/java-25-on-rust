/*
 * Port of OpenJDK 25 HotSpot gc/z/zNMT
 * (share/gc/z/zNMT.hpp / zNMT.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zNMT.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZNMT;

impl ZNMT {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zNMT";
}
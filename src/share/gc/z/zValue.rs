/*
 * Port of OpenJDK 25 HotSpot gc/z/zValue
 * (share/gc/z/zValue.hpp / zValue.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zValue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZValue;

impl ZValue {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zValue";
}
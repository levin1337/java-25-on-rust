/*
 * Port of OpenJDK 25 HotSpot gc/z/zNUMA
 * (share/gc/z/zNUMA.hpp / zNUMA.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zNUMA.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZNUMA;

impl ZNUMA {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zNUMA";
}
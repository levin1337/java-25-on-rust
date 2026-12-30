/*
 * Port of OpenJDK 25 HotSpot gc/z/zPageAge
 * (share/gc/z/zPageAge.hpp / zPageAge.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zPageAge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZPageAge;

impl ZPageAge {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zPageAge";
}
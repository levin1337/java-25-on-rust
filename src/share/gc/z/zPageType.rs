/*
 * Port of OpenJDK 25 HotSpot gc/z/zPageType
 * (share/gc/z/zPageType.hpp / zPageType.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zPageType.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZPageType;

impl ZPageType {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zPageType";
}
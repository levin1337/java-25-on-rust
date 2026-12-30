/*
 * Port of OpenJDK 25 HotSpot gc/z/zList
 * (share/gc/z/zList.hpp / zList.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zList.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZList;

impl ZList {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zList";
}
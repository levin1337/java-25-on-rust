/*
 * Port of OpenJDK 25 HotSpot gc/z/zBitMap
 * (share/gc/z/zBitMap.hpp / zBitMap.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zBitMap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZBitMap;

impl ZBitMap {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zBitMap";
}
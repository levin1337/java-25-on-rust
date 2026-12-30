/*
 * Port of OpenJDK 25 HotSpot gc/z/zGranuleMap
 * (share/gc/z/zGranuleMap.hpp / zGranuleMap.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zGranuleMap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZGranuleMap;

impl ZGranuleMap {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zGranuleMap";
}
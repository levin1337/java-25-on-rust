/*
 * Port of OpenJDK 25 HotSpot gc/z/zLiveMap
 * (share/gc/z/zLiveMap.hpp / zLiveMap.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zLiveMap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZLiveMap;

impl ZLiveMap {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zLiveMap";
}
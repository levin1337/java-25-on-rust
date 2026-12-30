/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1RegionPinCache
 * (share/gc/g1/g1RegionPinCache.hpp / g1RegionPinCache.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1RegionPinCache.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1RegionPinCache;

impl G1RegionPinCache {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1RegionPinCache";
}
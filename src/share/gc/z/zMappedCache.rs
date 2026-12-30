/*
 * Port of OpenJDK 25 HotSpot gc/z/zMappedCache
 * (share/gc/z/zMappedCache.hpp / zMappedCache.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zMappedCache.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZMappedCache;

impl ZMappedCache {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zMappedCache";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/zMarkCache
 * (share/gc/z/zMarkCache.hpp / zMarkCache.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zMarkCache.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZMarkCache;

impl ZMarkCache {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zMarkCache";
}
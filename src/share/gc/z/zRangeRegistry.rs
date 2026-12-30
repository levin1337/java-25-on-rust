/*
 * Port of OpenJDK 25 HotSpot gc/z/zRangeRegistry
 * (share/gc/z/zRangeRegistry.hpp / zRangeRegistry.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zRangeRegistry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZRangeRegistry;

impl ZRangeRegistry {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zRangeRegistry";
}
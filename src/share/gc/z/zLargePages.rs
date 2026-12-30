/*
 * Port of OpenJDK 25 HotSpot gc/z/zLargePages
 * (share/gc/z/zLargePages.hpp / zLargePages.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zLargePages.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZLargePages;

impl ZLargePages {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zLargePages";
}
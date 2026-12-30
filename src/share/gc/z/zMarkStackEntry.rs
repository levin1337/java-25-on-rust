/*
 * Port of OpenJDK 25 HotSpot gc/z/zMarkStackEntry
 * (share/gc/z/zMarkStackEntry.hpp / zMarkStackEntry.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zMarkStackEntry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZMarkStackEntry;

impl ZMarkStackEntry {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zMarkStackEntry";
}
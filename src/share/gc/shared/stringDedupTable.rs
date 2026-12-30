/*
 * Port of OpenJDK 25 HotSpot gc/shared/stringDedupTable
 * (share/gc/shared/stringDedupTable.hpp / stringDedupTable.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/stringDedupTable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StringDedupTable;

impl StringDedupTable {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/stringDedupTable";
}
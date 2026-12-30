/*
 * Port of OpenJDK 25 HotSpot gc/z/zPageTable
 * (share/gc/z/zPageTable.hpp / zPageTable.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zPageTable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZPageTable;

impl ZPageTable {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zPageTable";
}
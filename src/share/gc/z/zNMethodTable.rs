/*
 * Port of OpenJDK 25 HotSpot gc/z/zNMethodTable
 * (share/gc/z/zNMethodTable.hpp / zNMethodTable.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zNMethodTable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZNMethodTable;

impl ZNMethodTable {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zNMethodTable";
}
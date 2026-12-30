/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1BlockOffsetTable
 * (share/gc/g1/g1BlockOffsetTable.hpp / g1BlockOffsetTable.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1BlockOffsetTable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1BlockOffsetTable;

impl G1BlockOffsetTable {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1BlockOffsetTable";
}
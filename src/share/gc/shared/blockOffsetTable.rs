/*
 * Port of OpenJDK 25 HotSpot gc/shared/blockOffsetTable
 * (share/gc/shared/blockOffsetTable.hpp / blockOffsetTable.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/blockOffsetTable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlockOffsetTable;

impl BlockOffsetTable {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/blockOffsetTable";
}
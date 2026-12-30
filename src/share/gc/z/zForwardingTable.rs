/*
 * Port of OpenJDK 25 HotSpot gc/z/zForwardingTable
 * (share/gc/z/zForwardingTable.hpp / zForwardingTable.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zForwardingTable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZForwardingTable;

impl ZForwardingTable {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zForwardingTable";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/zNMethodTableEntry
 * (share/gc/z/zNMethodTableEntry.hpp / zNMethodTableEntry.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zNMethodTableEntry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZNMethodTableEntry;

impl ZNMethodTableEntry {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zNMethodTableEntry";
}
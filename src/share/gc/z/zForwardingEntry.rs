/*
 * Port of OpenJDK 25 HotSpot gc/z/zForwardingEntry
 * (share/gc/z/zForwardingEntry.hpp / zForwardingEntry.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zForwardingEntry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZForwardingEntry;

impl ZForwardingEntry {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zForwardingEntry";
}
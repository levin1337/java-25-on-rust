/*
 * Port of OpenJDK 25 HotSpot gc/z/zAllocationFlags
 * (share/gc/z/zAllocationFlags.hpp / zAllocationFlags.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zAllocationFlags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZAllocationFlags;

impl ZAllocationFlags {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zAllocationFlags";
}
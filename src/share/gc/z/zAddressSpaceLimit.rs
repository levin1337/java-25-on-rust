/*
 * Port of OpenJDK 25 HotSpot gc/z/zAddressSpaceLimit
 * (share/gc/z/zAddressSpaceLimit.hpp / zAddressSpaceLimit.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zAddressSpaceLimit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZAddressSpaceLimit;

impl ZAddressSpaceLimit {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zAddressSpaceLimit";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/zAddress
 * (share/gc/z/zAddress.hpp / zAddress.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zAddress.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZAddress;

impl ZAddress {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zAddress";
}
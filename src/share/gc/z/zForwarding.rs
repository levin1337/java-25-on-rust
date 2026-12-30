/*
 * Port of OpenJDK 25 HotSpot gc/z/zForwarding
 * (share/gc/z/zForwarding.hpp / zForwarding.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zForwarding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZForwarding;

impl ZForwarding {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zForwarding";
}
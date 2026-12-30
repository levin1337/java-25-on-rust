/*
 * Port of OpenJDK 25 HotSpot gc/shared/fullGCForwarding
 * (share/gc/shared/fullGCForwarding.hpp / fullGCForwarding.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/fullGCForwarding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FullGCForwarding;

impl FullGCForwarding {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/fullGCForwarding";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shared/isGCActiveMark
 * (share/gc/shared/isGCActiveMark.hpp / isGCActiveMark.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/isGCActiveMark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IsGCActiveMark;

impl IsGCActiveMark {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/isGCActiveMark";
}
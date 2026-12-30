/*
 * Port of OpenJDK 25 HotSpot gc/z/zRemembered
 * (share/gc/z/zRemembered.hpp / zRemembered.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zRemembered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZRemembered;

impl ZRemembered {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zRemembered";
}
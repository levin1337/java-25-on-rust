/*
 * Port of OpenJDK 25 HotSpot gc/z/zGlobals
 * (share/gc/z/zGlobals.hpp / zGlobals.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zGlobals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZGlobals;

impl ZGlobals {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zGlobals";
}
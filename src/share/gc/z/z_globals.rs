/*
 * Port of OpenJDK 25 HotSpot gc/z/z_globals
 * (share/gc/z/z_globals.hpp / z_globals.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/z_globals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZGlobals;

impl ZGlobals {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/z_globals";
}
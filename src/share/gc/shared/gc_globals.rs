/*
 * Port of OpenJDK 25 HotSpot gc/shared/gc_globals
 * (share/gc/shared/gc_globals.hpp / gc_globals.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gc_globals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcGlobals;

impl GcGlobals {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gc_globals";
}
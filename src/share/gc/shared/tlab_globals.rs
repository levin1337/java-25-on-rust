/*
 * Port of OpenJDK 25 HotSpot gc/shared/tlab_globals
 * (share/gc/shared/tlab_globals.hpp / tlab_globals.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/tlab_globals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TlabGlobals;

impl TlabGlobals {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/tlab_globals";
}
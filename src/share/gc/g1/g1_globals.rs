/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1_globals
 * (share/gc/g1/g1_globals.hpp / g1_globals.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1_globals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1Globals;

impl G1Globals {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1_globals";
}
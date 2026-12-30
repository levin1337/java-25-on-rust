/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1EdenRegions
 * (share/gc/g1/g1EdenRegions.hpp / g1EdenRegions.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1EdenRegions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1EdenRegions;

impl G1EdenRegions {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1EdenRegions";
}
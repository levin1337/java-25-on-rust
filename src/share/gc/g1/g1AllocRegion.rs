/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1AllocRegion
 * (share/gc/g1/g1AllocRegion.hpp / g1AllocRegion.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1AllocRegion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1AllocRegion;

impl G1AllocRegion {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1AllocRegion";
}
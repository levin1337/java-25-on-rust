/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1SurvivorRegions
 * (share/gc/g1/g1SurvivorRegions.hpp / g1SurvivorRegions.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1SurvivorRegions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1SurvivorRegions;

impl G1SurvivorRegions {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1SurvivorRegions";
}
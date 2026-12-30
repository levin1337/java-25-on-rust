/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1EvacFailureRegions
 * (share/gc/g1/g1EvacFailureRegions.hpp / g1EvacFailureRegions.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1EvacFailureRegions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1EvacFailureRegions;

impl G1EvacFailureRegions {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1EvacFailureRegions";
}
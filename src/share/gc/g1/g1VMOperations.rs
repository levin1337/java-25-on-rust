/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1VMOperations
 * (share/gc/g1/g1VMOperations.hpp / g1VMOperations.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1VMOperations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1VMOperations;

impl G1VMOperations {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1VMOperations";
}
/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1CardSetContainers
 * (share/gc/g1/g1CardSetContainers.hpp / g1CardSetContainers.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1CardSetContainers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1CardSetContainers;

impl G1CardSetContainers {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1CardSetContainers";
}
/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1NUMA
 * (share/gc/g1/g1NUMA.hpp / g1NUMA.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1NUMA.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1NUMA;

impl G1NUMA {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1NUMA";
}
/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1CommittedRegionMap
 * (share/gc/g1/g1CommittedRegionMap.hpp / g1CommittedRegionMap.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1CommittedRegionMap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1CommittedRegionMap;

impl G1CommittedRegionMap {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1CommittedRegionMap";
}
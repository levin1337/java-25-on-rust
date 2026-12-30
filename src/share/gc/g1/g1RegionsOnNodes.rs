/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1RegionsOnNodes
 * (share/gc/g1/g1RegionsOnNodes.hpp / g1RegionsOnNodes.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1RegionsOnNodes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1RegionsOnNodes;

impl G1RegionsOnNodes {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1RegionsOnNodes";
}
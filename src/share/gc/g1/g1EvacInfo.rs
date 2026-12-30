/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1EvacInfo
 * (share/gc/g1/g1EvacInfo.hpp / g1EvacInfo.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1EvacInfo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1EvacInfo;

impl G1EvacInfo {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1EvacInfo";
}
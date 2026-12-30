/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1GCPauseType
 * (share/gc/g1/g1GCPauseType.hpp / g1GCPauseType.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1GCPauseType.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1GCPauseType;

impl G1GCPauseType {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1GCPauseType";
}
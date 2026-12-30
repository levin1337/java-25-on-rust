/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1ThreadLocalData
 * (share/gc/g1/g1ThreadLocalData.hpp / g1ThreadLocalData.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1ThreadLocalData.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1ThreadLocalData;

impl G1ThreadLocalData {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1ThreadLocalData";
}
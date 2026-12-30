/*
 * Port of OpenJDK 25 HotSpot gc/shared/scavengableNMethodsData
 * (share/gc/shared/scavengableNMethodsData.hpp / scavengableNMethodsData.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/scavengableNMethodsData.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScavengableNMethodsData;

impl ScavengableNMethodsData {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/scavengableNMethodsData";
}
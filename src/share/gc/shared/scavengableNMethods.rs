/*
 * Port of OpenJDK 25 HotSpot gc/shared/scavengableNMethods
 * (share/gc/shared/scavengableNMethods.hpp / scavengableNMethods.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/scavengableNMethods.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScavengableNMethods;

impl ScavengableNMethods {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/scavengableNMethods";
}
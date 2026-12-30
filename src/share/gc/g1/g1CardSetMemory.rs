/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1CardSetMemory
 * (share/gc/g1/g1CardSetMemory.hpp / g1CardSetMemory.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1CardSetMemory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1CardSetMemory;

impl G1CardSetMemory {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1CardSetMemory";
}
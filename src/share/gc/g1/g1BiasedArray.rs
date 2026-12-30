/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1BiasedArray
 * (share/gc/g1/g1BiasedArray.hpp / g1BiasedArray.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1BiasedArray.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1BiasedArray;

impl G1BiasedArray {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1BiasedArray";
}
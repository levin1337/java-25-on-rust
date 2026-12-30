/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1Arguments
 * (share/gc/g1/g1Arguments.hpp / g1Arguments.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1Arguments.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1Arguments;

impl G1Arguments {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1Arguments";
}
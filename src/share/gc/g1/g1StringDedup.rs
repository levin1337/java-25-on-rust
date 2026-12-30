/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1StringDedup
 * (share/gc/g1/g1StringDedup.hpp / g1StringDedup.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1StringDedup.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1StringDedup;

impl G1StringDedup {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1StringDedup";
}
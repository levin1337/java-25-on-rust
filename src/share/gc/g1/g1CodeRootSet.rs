/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1CodeRootSet
 * (share/gc/g1/g1CodeRootSet.hpp / g1CodeRootSet.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1CodeRootSet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1CodeRootSet;

impl G1CodeRootSet {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1CodeRootSet";
}
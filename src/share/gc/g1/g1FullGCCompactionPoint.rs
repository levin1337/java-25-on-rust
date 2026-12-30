/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1FullGCCompactionPoint
 * (share/gc/g1/g1FullGCCompactionPoint.hpp / g1FullGCCompactionPoint.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1FullGCCompactionPoint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1FullGCCompactionPoint;

impl G1FullGCCompactionPoint {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1FullGCCompactionPoint";
}
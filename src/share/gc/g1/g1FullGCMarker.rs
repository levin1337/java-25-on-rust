/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1FullGCMarker
 * (share/gc/g1/g1FullGCMarker.hpp / g1FullGCMarker.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1FullGCMarker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1FullGCMarker;

impl G1FullGCMarker {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1FullGCMarker";
}
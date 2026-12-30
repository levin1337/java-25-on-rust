/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1FullGCOopClosures
 * (share/gc/g1/g1FullGCOopClosures.hpp / g1FullGCOopClosures.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1FullGCOopClosures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1FullGCOopClosures;

impl G1FullGCOopClosures {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1FullGCOopClosures";
}
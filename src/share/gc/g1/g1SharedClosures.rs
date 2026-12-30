/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1SharedClosures
 * (share/gc/g1/g1SharedClosures.hpp / g1SharedClosures.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1SharedClosures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1SharedClosures;

impl G1SharedClosures {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1SharedClosures";
}
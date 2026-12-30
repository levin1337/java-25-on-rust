/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1RootClosures
 * (share/gc/g1/g1RootClosures.hpp / g1RootClosures.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1RootClosures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1RootClosures;

impl G1RootClosures {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1RootClosures";
}
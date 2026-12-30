/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1RemSetTrackingPolicy
 * (share/gc/g1/g1RemSetTrackingPolicy.hpp / g1RemSetTrackingPolicy.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1RemSetTrackingPolicy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1RemSetTrackingPolicy;

impl G1RemSetTrackingPolicy {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1RemSetTrackingPolicy";
}
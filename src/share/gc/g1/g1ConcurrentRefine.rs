/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1ConcurrentRefine
 * (share/gc/g1/g1ConcurrentRefine.hpp / g1ConcurrentRefine.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1ConcurrentRefine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1ConcurrentRefine;

impl G1ConcurrentRefine {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1ConcurrentRefine";
}
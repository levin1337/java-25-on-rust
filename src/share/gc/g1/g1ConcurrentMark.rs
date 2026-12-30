/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1ConcurrentMark
 * (share/gc/g1/g1ConcurrentMark.hpp / g1ConcurrentMark.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1ConcurrentMark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1ConcurrentMark;

impl G1ConcurrentMark {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1ConcurrentMark";
}
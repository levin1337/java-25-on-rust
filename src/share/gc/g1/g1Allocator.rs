/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1Allocator
 * (share/gc/g1/g1Allocator.hpp / g1Allocator.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1Allocator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1Allocator;

impl G1Allocator {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1Allocator";
}
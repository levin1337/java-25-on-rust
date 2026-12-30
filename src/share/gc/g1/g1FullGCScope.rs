/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1FullGCScope
 * (share/gc/g1/g1FullGCScope.hpp / g1FullGCScope.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1FullGCScope.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1FullGCScope;

impl G1FullGCScope {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1FullGCScope";
}
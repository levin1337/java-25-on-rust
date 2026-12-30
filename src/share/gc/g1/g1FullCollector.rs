/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1FullCollector
 * (share/gc/g1/g1FullCollector.hpp / g1FullCollector.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1FullCollector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1FullCollector;

impl G1FullCollector {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1FullCollector";
}
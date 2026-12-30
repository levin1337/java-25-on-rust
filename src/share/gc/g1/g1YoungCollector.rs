/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1YoungCollector
 * (share/gc/g1/g1YoungCollector.hpp / g1YoungCollector.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1YoungCollector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1YoungCollector;

impl G1YoungCollector {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1YoungCollector";
}
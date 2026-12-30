/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1RootProcessor
 * (share/gc/g1/g1RootProcessor.hpp / g1RootProcessor.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1RootProcessor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1RootProcessor;

impl G1RootProcessor {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1RootProcessor";
}
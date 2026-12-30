/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1Trace
 * (share/gc/g1/g1Trace.hpp / g1Trace.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1Trace.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1Trace;

impl G1Trace {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1Trace";
}
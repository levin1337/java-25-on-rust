/*
 * Port of OpenJDK 25 HotSpot gc/z/zTracer
 * (share/gc/z/zTracer.hpp / zTracer.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zTracer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZTracer;

impl ZTracer {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zTracer";
}
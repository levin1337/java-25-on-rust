/*
 * Port of OpenJDK 25 HotSpot gc/shared/allocTracer
 * (share/gc/shared/allocTracer.hpp / allocTracer.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/allocTracer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AllocTracer;

impl AllocTracer {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/allocTracer";
}
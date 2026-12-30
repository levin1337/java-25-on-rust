/*
 * Port of OpenJDK 25 HotSpot gc/shared/ageTableTracer
 * (share/gc/shared/ageTableTracer.hpp / ageTableTracer.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/ageTableTracer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AgeTableTracer;

impl AgeTableTracer {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/ageTableTracer";
}
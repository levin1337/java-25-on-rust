/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcHeapSummary
 * (share/gc/shared/gcHeapSummary.hpp / gcHeapSummary.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcHeapSummary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcHeapSummary;

impl GcHeapSummary {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcHeapSummary";
}
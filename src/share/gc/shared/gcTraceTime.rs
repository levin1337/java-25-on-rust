/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcTraceTime
 * (share/gc/shared/gcTraceTime.hpp / gcTraceTime.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcTraceTime.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcTraceTime;

impl GcTraceTime {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcTraceTime";
}
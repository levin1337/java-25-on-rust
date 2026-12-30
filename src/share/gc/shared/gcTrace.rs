/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcTrace
 * (share/gc/shared/gcTrace.hpp / gcTrace.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcTrace.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcTrace;

impl GcTrace {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcTrace";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shared/concurrentGCBreakpoints
 * (share/gc/shared/concurrentGCBreakpoints.hpp / concurrentGCBreakpoints.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/concurrentGCBreakpoints.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConcurrentGCBreakpoints;

impl ConcurrentGCBreakpoints {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/concurrentGCBreakpoints";
}
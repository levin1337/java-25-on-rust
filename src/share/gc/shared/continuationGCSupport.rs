/*
 * Port of OpenJDK 25 HotSpot gc/shared/continuationGCSupport
 * (share/gc/shared/continuationGCSupport.hpp / continuationGCSupport.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/continuationGCSupport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContinuationGCSupport;

impl ContinuationGCSupport {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/continuationGCSupport";
}
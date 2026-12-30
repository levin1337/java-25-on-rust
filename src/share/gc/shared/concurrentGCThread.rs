/*
 * Port of OpenJDK 25 HotSpot gc/shared/concurrentGCThread
 * (share/gc/shared/concurrentGCThread.hpp / concurrentGCThread.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/concurrentGCThread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConcurrentGCThread;

impl ConcurrentGCThread {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/concurrentGCThread";
}
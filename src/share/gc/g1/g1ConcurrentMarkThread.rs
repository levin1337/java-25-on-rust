/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1ConcurrentMarkThread
 * (share/gc/g1/g1ConcurrentMarkThread.hpp / g1ConcurrentMarkThread.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1ConcurrentMarkThread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1ConcurrentMarkThread;

impl G1ConcurrentMarkThread {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1ConcurrentMarkThread";
}
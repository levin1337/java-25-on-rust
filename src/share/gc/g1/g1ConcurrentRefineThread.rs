/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1ConcurrentRefineThread
 * (share/gc/g1/g1ConcurrentRefineThread.hpp / g1ConcurrentRefineThread.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1ConcurrentRefineThread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1ConcurrentRefineThread;

impl G1ConcurrentRefineThread {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1ConcurrentRefineThread";
}
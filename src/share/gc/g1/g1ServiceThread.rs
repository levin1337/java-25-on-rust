/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1ServiceThread
 * (share/gc/g1/g1ServiceThread.hpp / g1ServiceThread.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1ServiceThread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1ServiceThread;

impl G1ServiceThread {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1ServiceThread";
}
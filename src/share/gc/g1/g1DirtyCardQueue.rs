/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1DirtyCardQueue
 * (share/gc/g1/g1DirtyCardQueue.hpp / g1DirtyCardQueue.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1DirtyCardQueue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1DirtyCardQueue;

impl G1DirtyCardQueue {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1DirtyCardQueue";
}
/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1MonotonicArenaFreePool
 * (share/gc/g1/g1MonotonicArenaFreePool.hpp / g1MonotonicArenaFreePool.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1MonotonicArenaFreePool.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1MonotonicArenaFreePool;

impl G1MonotonicArenaFreePool {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1MonotonicArenaFreePool";
}
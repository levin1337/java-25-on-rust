/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1MemoryPool
 * (share/gc/g1/g1MemoryPool.hpp / g1MemoryPool.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1MemoryPool.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1MemoryPool;

impl G1MemoryPool {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1MemoryPool";
}
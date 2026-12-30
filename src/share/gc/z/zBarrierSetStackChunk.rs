/*
 * Port of OpenJDK 25 HotSpot gc/z/zBarrierSetStackChunk
 * (share/gc/z/zBarrierSetStackChunk.hpp / zBarrierSetStackChunk.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zBarrierSetStackChunk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZBarrierSetStackChunk;

impl ZBarrierSetStackChunk {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zBarrierSetStackChunk";
}
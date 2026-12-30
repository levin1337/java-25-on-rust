/*
 * Port of OpenJDK 25 HotSpot gc/shared/barrierSetStackChunk
 * (share/gc/shared/barrierSetStackChunk.hpp / barrierSetStackChunk.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/barrierSetStackChunk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BarrierSetStackChunk;

impl BarrierSetStackChunk {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/barrierSetStackChunk";
}
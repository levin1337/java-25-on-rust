/*
 * Port of OpenJDK 25 HotSpot gc/z/zStackChunkGCData
 * (share/gc/z/zStackChunkGCData.hpp / zStackChunkGCData.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zStackChunkGCData.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZStackChunkGCData;

impl ZStackChunkGCData {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zStackChunkGCData";
}
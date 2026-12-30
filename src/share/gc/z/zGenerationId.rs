/*
 * Port of OpenJDK 25 HotSpot gc/z/zGenerationId
 * (share/gc/z/zGenerationId.hpp / zGenerationId.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zGenerationId.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZGenerationId;

impl ZGenerationId {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zGenerationId";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/zStoreBarrierBuffer
 * (share/gc/z/zStoreBarrierBuffer.hpp / zStoreBarrierBuffer.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zStoreBarrierBuffer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZStoreBarrierBuffer;

impl ZStoreBarrierBuffer {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zStoreBarrierBuffer";
}
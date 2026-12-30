/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahBarrierSetStackChunk
 * (share/gc/shenandoah/shenandoahBarrierSetStackChunk.hpp / shenandoahBarrierSetStackChunk.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahBarrierSetStackChunk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahBarrierSetStackChunk;

impl ShenandoahBarrierSetStackChunk {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahBarrierSetStackChunk";
}
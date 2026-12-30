/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahBarrierSetAssembler
 * (share/gc/shenandoah/shenandoahBarrierSetAssembler.hpp / shenandoahBarrierSetAssembler.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahBarrierSetAssembler.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahBarrierSetAssembler;

impl ShenandoahBarrierSetAssembler {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahBarrierSetAssembler";
}
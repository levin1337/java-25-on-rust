/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahBarrierSetClone
 * (share/gc/shenandoah/shenandoahBarrierSetClone.hpp / shenandoahBarrierSetClone.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahBarrierSetClone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahBarrierSetClone;

impl ShenandoahBarrierSetClone {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahBarrierSetClone";
}
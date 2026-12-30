/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahBarrierSetC2
 * (share/gc/shenandoah/shenandoahBarrierSetC2.hpp / shenandoahBarrierSetC2.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahBarrierSetC2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahBarrierSetC2;

impl ShenandoahBarrierSetC2 {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahBarrierSetC2";
}
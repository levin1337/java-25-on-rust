/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahBarrierSetC1
 * (share/gc/shenandoah/shenandoahBarrierSetC1.hpp / shenandoahBarrierSetC1.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahBarrierSetC1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahBarrierSetC1;

impl ShenandoahBarrierSetC1 {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahBarrierSetC1";
}
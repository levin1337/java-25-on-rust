/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahBarrierSetNMethod
 * (share/gc/shenandoah/shenandoahBarrierSetNMethod.hpp / shenandoahBarrierSetNMethod.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahBarrierSetNMethod.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahBarrierSetNMethod;

impl ShenandoahBarrierSetNMethod {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahBarrierSetNMethod";
}
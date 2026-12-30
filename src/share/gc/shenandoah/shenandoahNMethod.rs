/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahNMethod
 * (share/gc/shenandoah/shenandoahNMethod.hpp / shenandoahNMethod.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahNMethod.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahNMethod;

impl ShenandoahNMethod {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahNMethod";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahRuntime
 * (share/gc/shenandoah/shenandoahRuntime.hpp / shenandoahRuntime.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahRuntime.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahRuntime;

impl ShenandoahRuntime {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahRuntime";
}
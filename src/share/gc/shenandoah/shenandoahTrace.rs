/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahTrace
 * (share/gc/shenandoah/shenandoahTrace.hpp / shenandoahTrace.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahTrace.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahTrace;

impl ShenandoahTrace {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahTrace";
}
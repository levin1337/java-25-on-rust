/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahFullGC
 * (share/gc/shenandoah/shenandoahFullGC.hpp / shenandoahFullGC.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahFullGC.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahFullGC;

impl ShenandoahFullGC {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahFullGC";
}
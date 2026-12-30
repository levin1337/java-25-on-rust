/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahOldGC
 * (share/gc/shenandoah/shenandoahOldGC.hpp / shenandoahOldGC.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahOldGC.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahOldGC;

impl ShenandoahOldGC {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahOldGC";
}
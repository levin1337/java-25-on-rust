/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahGC
 * (share/gc/shenandoah/shenandoahGC.hpp / shenandoahGC.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahGC.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahGC;

impl ShenandoahGC {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahGC";
}
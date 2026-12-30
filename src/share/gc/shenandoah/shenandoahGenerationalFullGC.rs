/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahGenerationalFullGC
 * (share/gc/shenandoah/shenandoahGenerationalFullGC.hpp / shenandoahGenerationalFullGC.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahGenerationalFullGC.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahGenerationalFullGC;

impl ShenandoahGenerationalFullGC {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahGenerationalFullGC";
}
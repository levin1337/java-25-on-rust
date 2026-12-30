/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahConcurrentGC
 * (share/gc/shenandoah/shenandoahConcurrentGC.hpp / shenandoahConcurrentGC.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahConcurrentGC.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahConcurrentGC;

impl ShenandoahConcurrentGC {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahConcurrentGC";
}
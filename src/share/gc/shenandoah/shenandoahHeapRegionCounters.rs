/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahHeapRegionCounters
 * (share/gc/shenandoah/shenandoahHeapRegionCounters.hpp / shenandoahHeapRegionCounters.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahHeapRegionCounters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahHeapRegionCounters;

impl ShenandoahHeapRegionCounters {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahHeapRegionCounters";
}
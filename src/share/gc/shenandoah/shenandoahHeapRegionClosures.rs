/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahHeapRegionClosures
 * (share/gc/shenandoah/shenandoahHeapRegionClosures.hpp / shenandoahHeapRegionClosures.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahHeapRegionClosures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahHeapRegionClosures;

impl ShenandoahHeapRegionClosures {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahHeapRegionClosures";
}
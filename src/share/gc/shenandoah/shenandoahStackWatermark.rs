/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahStackWatermark
 * (share/gc/shenandoah/shenandoahStackWatermark.hpp / shenandoahStackWatermark.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahStackWatermark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahStackWatermark;

impl ShenandoahStackWatermark {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahStackWatermark";
}
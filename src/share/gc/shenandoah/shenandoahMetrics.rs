/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahMetrics
 * (share/gc/shenandoah/shenandoahMetrics.hpp / shenandoahMetrics.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahMetrics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahMetrics;

impl ShenandoahMetrics {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahMetrics";
}
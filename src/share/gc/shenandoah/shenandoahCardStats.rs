/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahCardStats
 * (share/gc/shenandoah/shenandoahCardStats.hpp / shenandoahCardStats.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahCardStats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahCardStats;

impl ShenandoahCardStats {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahCardStats";
}
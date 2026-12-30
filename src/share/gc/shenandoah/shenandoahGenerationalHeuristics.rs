/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahGenerationalHeuristics
 * (share/gc/shenandoah/shenandoahGenerationalHeuristics.hpp / shenandoahGenerationalHeuristics.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahGenerationalHeuristics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahGenerationalHeuristics;

impl ShenandoahGenerationalHeuristics {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahGenerationalHeuristics";
}
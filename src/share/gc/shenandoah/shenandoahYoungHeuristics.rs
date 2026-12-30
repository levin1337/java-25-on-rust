/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahYoungHeuristics
 * (share/gc/shenandoah/shenandoahYoungHeuristics.hpp / shenandoahYoungHeuristics.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahYoungHeuristics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahYoungHeuristics;

impl ShenandoahYoungHeuristics {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahYoungHeuristics";
}
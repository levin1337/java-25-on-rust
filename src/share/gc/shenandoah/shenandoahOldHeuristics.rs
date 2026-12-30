/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahOldHeuristics
 * (share/gc/shenandoah/shenandoahOldHeuristics.hpp / shenandoahOldHeuristics.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahOldHeuristics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahOldHeuristics;

impl ShenandoahOldHeuristics {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahOldHeuristics";
}
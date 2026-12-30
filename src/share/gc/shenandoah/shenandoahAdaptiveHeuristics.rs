/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahAdaptiveHeuristics
 * (share/gc/shenandoah/shenandoahAdaptiveHeuristics.hpp / shenandoahAdaptiveHeuristics.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahAdaptiveHeuristics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahAdaptiveHeuristics;

impl ShenandoahAdaptiveHeuristics {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahAdaptiveHeuristics";
}
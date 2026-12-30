/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahPassiveHeuristics
 * (share/gc/shenandoah/shenandoahPassiveHeuristics.hpp / shenandoahPassiveHeuristics.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahPassiveHeuristics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahPassiveHeuristics;

impl ShenandoahPassiveHeuristics {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahPassiveHeuristics";
}
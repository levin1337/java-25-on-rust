/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahAggressiveHeuristics
 * (share/gc/shenandoah/shenandoahAggressiveHeuristics.hpp / shenandoahAggressiveHeuristics.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahAggressiveHeuristics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahAggressiveHeuristics;

impl ShenandoahAggressiveHeuristics {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahAggressiveHeuristics";
}
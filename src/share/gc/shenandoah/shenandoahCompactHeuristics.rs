/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahCompactHeuristics
 * (share/gc/shenandoah/shenandoahCompactHeuristics.hpp / shenandoahCompactHeuristics.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahCompactHeuristics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahCompactHeuristics;

impl ShenandoahCompactHeuristics {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahCompactHeuristics";
}
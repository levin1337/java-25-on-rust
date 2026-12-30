/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahStaticHeuristics
 * (share/gc/shenandoah/shenandoahStaticHeuristics.hpp / shenandoahStaticHeuristics.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahStaticHeuristics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahStaticHeuristics;

impl ShenandoahStaticHeuristics {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahStaticHeuristics";
}
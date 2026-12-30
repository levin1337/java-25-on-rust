/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahGlobalHeuristics
 * (share/gc/shenandoah/shenandoahGlobalHeuristics.hpp / shenandoahGlobalHeuristics.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahGlobalHeuristics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahGlobalHeuristics;

impl ShenandoahGlobalHeuristics {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahGlobalHeuristics";
}
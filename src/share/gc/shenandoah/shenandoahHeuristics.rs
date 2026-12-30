/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahHeuristics
 * (share/gc/shenandoah/shenandoahHeuristics.hpp / shenandoahHeuristics.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahHeuristics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahHeuristics;

impl ShenandoahHeuristics {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahHeuristics";
}
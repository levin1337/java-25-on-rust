/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahParallelCleaning
 * (share/gc/shenandoah/shenandoahParallelCleaning.hpp / shenandoahParallelCleaning.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahParallelCleaning.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahParallelCleaning;

impl ShenandoahParallelCleaning {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahParallelCleaning";
}
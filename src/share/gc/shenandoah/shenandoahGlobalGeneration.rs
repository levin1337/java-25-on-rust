/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahGlobalGeneration
 * (share/gc/shenandoah/shenandoahGlobalGeneration.hpp / shenandoahGlobalGeneration.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahGlobalGeneration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahGlobalGeneration;

impl ShenandoahGlobalGeneration {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahGlobalGeneration";
}
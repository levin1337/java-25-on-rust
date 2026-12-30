/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahOldGeneration
 * (share/gc/shenandoah/shenandoahOldGeneration.hpp / shenandoahOldGeneration.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahOldGeneration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahOldGeneration;

impl ShenandoahOldGeneration {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahOldGeneration";
}
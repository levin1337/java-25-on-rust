/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahGeneration
 * (share/gc/shenandoah/shenandoahGeneration.hpp / shenandoahGeneration.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahGeneration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahGeneration;

impl ShenandoahGeneration {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahGeneration";
}
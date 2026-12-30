/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahYoungGeneration
 * (share/gc/shenandoah/shenandoahYoungGeneration.hpp / shenandoahYoungGeneration.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahYoungGeneration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahYoungGeneration;

impl ShenandoahYoungGeneration {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahYoungGeneration";
}
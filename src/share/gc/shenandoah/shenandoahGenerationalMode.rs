/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahGenerationalMode
 * (share/gc/shenandoah/shenandoahGenerationalMode.hpp / shenandoahGenerationalMode.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahGenerationalMode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahGenerationalMode;

impl ShenandoahGenerationalMode {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahGenerationalMode";
}
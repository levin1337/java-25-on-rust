/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahAsserts
 * (share/gc/shenandoah/shenandoahAsserts.hpp / shenandoahAsserts.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahAsserts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahAsserts;

impl ShenandoahAsserts {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahAsserts";
}
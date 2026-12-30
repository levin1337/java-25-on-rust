/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahSupport
 * (share/gc/shenandoah/shenandoahSupport.hpp / shenandoahSupport.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahSupport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahSupport;

impl ShenandoahSupport {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahSupport";
}
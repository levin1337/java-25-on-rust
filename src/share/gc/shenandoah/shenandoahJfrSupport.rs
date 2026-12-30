/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahJfrSupport
 * (share/gc/shenandoah/shenandoahJfrSupport.hpp / shenandoahJfrSupport.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahJfrSupport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahJfrSupport;

impl ShenandoahJfrSupport {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahJfrSupport";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahBreakpoint
 * (share/gc/shenandoah/shenandoahBreakpoint.hpp / shenandoahBreakpoint.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahBreakpoint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahBreakpoint;

impl ShenandoahBreakpoint {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahBreakpoint";
}
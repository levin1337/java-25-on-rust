/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahMode
 * (share/gc/shenandoah/shenandoahMode.hpp / shenandoahMode.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahMode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahMode;

impl ShenandoahMode {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahMode";
}
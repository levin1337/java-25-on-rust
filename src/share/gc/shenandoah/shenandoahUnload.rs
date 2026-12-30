/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahUnload
 * (share/gc/shenandoah/shenandoahUnload.hpp / shenandoahUnload.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahUnload.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahUnload;

impl ShenandoahUnload {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahUnload";
}
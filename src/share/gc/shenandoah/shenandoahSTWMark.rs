/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahSTWMark
 * (share/gc/shenandoah/shenandoahSTWMark.hpp / shenandoahSTWMark.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahSTWMark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahSTWMark;

impl ShenandoahSTWMark {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahSTWMark";
}
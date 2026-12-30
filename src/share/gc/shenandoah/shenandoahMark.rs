/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahMark
 * (share/gc/shenandoah/shenandoahMark.hpp / shenandoahMark.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahMark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahMark;

impl ShenandoahMark {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahMark";
}
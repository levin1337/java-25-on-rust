/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahPadding
 * (share/gc/shenandoah/shenandoahPadding.hpp / shenandoahPadding.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahPadding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahPadding;

impl ShenandoahPadding {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahPadding";
}
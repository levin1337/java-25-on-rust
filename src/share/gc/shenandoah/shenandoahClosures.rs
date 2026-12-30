/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahClosures
 * (share/gc/shenandoah/shenandoahClosures.hpp / shenandoahClosures.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahClosures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahClosures;

impl ShenandoahClosures {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahClosures";
}
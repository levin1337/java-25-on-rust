/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahCodeRoots
 * (share/gc/shenandoah/shenandoahCodeRoots.hpp / shenandoahCodeRoots.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahCodeRoots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahCodeRoots;

impl ShenandoahCodeRoots {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahCodeRoots";
}
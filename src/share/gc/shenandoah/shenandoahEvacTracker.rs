/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahEvacTracker
 * (share/gc/shenandoah/shenandoahEvacTracker.hpp / shenandoahEvacTracker.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahEvacTracker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahEvacTracker;

impl ShenandoahEvacTracker {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahEvacTracker";
}
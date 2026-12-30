/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahMmuTracker
 * (share/gc/shenandoah/shenandoahMmuTracker.hpp / shenandoahMmuTracker.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahMmuTracker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahMmuTracker;

impl ShenandoahMmuTracker {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahMmuTracker";
}
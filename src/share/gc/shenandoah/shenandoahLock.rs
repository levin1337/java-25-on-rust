/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahLock
 * (share/gc/shenandoah/shenandoahLock.hpp / shenandoahLock.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahLock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahLock;

impl ShenandoahLock {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahLock";
}
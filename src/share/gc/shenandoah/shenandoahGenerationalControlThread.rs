/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahGenerationalControlThread
 * (share/gc/shenandoah/shenandoahGenerationalControlThread.hpp / shenandoahGenerationalControlThread.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahGenerationalControlThread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahGenerationalControlThread;

impl ShenandoahGenerationalControlThread {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahGenerationalControlThread";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahControlThread
 * (share/gc/shenandoah/shenandoahControlThread.hpp / shenandoahControlThread.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahControlThread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahControlThread;

impl ShenandoahControlThread {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahControlThread";
}
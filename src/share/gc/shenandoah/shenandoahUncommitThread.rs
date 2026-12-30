/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahUncommitThread
 * (share/gc/shenandoah/shenandoahUncommitThread.hpp / shenandoahUncommitThread.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahUncommitThread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahUncommitThread;

impl ShenandoahUncommitThread {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahUncommitThread";
}
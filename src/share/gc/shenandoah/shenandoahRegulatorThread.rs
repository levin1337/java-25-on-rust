/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahRegulatorThread
 * (share/gc/shenandoah/shenandoahRegulatorThread.hpp / shenandoahRegulatorThread.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahRegulatorThread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahRegulatorThread;

impl ShenandoahRegulatorThread {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahRegulatorThread";
}
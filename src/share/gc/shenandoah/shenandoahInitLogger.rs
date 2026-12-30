/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahInitLogger
 * (share/gc/shenandoah/shenandoahInitLogger.hpp / shenandoahInitLogger.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahInitLogger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahInitLogger;

impl ShenandoahInitLogger {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahInitLogger";
}
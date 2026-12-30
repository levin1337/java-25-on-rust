/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahRootProcessor
 * (share/gc/shenandoah/shenandoahRootProcessor.hpp / shenandoahRootProcessor.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahRootProcessor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahRootProcessor;

impl ShenandoahRootProcessor {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahRootProcessor";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahReferenceProcessor
 * (share/gc/shenandoah/shenandoahReferenceProcessor.hpp / shenandoahReferenceProcessor.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahReferenceProcessor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahReferenceProcessor;

impl ShenandoahReferenceProcessor {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahReferenceProcessor";
}
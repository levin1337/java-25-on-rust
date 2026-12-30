/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahGenerationalEvacuationTask
 * (share/gc/shenandoah/shenandoahGenerationalEvacuationTask.hpp / shenandoahGenerationalEvacuationTask.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahGenerationalEvacuationTask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahGenerationalEvacuationTask;

impl ShenandoahGenerationalEvacuationTask {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahGenerationalEvacuationTask";
}
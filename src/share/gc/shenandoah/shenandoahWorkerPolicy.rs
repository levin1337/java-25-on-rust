/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahWorkerPolicy
 * (share/gc/shenandoah/shenandoahWorkerPolicy.hpp / shenandoahWorkerPolicy.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahWorkerPolicy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahWorkerPolicy;

impl ShenandoahWorkerPolicy {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahWorkerPolicy";
}
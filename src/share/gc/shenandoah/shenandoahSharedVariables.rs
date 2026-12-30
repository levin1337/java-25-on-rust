/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahSharedVariables
 * (share/gc/shenandoah/shenandoahSharedVariables.hpp / shenandoahSharedVariables.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahSharedVariables.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahSharedVariables;

impl ShenandoahSharedVariables {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahSharedVariables";
}
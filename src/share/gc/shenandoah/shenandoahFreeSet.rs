/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahFreeSet
 * (share/gc/shenandoah/shenandoahFreeSet.hpp / shenandoahFreeSet.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahFreeSet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahFreeSet;

impl ShenandoahFreeSet {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahFreeSet";
}
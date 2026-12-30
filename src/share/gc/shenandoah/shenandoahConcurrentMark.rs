/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahConcurrentMark
 * (share/gc/shenandoah/shenandoahConcurrentMark.hpp / shenandoahConcurrentMark.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahConcurrentMark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahConcurrentMark;

impl ShenandoahConcurrentMark {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahConcurrentMark";
}
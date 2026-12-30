/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahGenerationalHeap
 * (share/gc/shenandoah/shenandoahGenerationalHeap.hpp / shenandoahGenerationalHeap.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahGenerationalHeap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahGenerationalHeap;

impl ShenandoahGenerationalHeap {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahGenerationalHeap";
}
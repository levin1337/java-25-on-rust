/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahMemoryPool
 * (share/gc/shenandoah/shenandoahMemoryPool.hpp / shenandoahMemoryPool.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahMemoryPool.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahMemoryPool;

impl ShenandoahMemoryPool {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahMemoryPool";
}
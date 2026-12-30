/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahThreadLocalData
 * (share/gc/shenandoah/shenandoahThreadLocalData.hpp / shenandoahThreadLocalData.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahThreadLocalData.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahThreadLocalData;

impl ShenandoahThreadLocalData {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahThreadLocalData";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahDegeneratedGC
 * (share/gc/shenandoah/shenandoahDegeneratedGC.hpp / shenandoahDegeneratedGC.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahDegeneratedGC.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahDegeneratedGC;

impl ShenandoahDegeneratedGC {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahDegeneratedGC";
}
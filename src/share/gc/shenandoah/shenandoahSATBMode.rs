/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahSATBMode
 * (share/gc/shenandoah/shenandoahSATBMode.hpp / shenandoahSATBMode.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahSATBMode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahSATBMode;

impl ShenandoahSATBMode {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahSATBMode";
}
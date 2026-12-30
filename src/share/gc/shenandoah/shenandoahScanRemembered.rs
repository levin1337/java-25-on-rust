/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahScanRemembered
 * (share/gc/shenandoah/shenandoahScanRemembered.hpp / shenandoahScanRemembered.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahScanRemembered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahScanRemembered;

impl ShenandoahScanRemembered {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahScanRemembered";
}
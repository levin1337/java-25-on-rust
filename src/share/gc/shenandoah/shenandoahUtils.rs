/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahUtils
 * (share/gc/shenandoah/shenandoahUtils.hpp / shenandoahUtils.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahUtils.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahUtils;

impl ShenandoahUtils {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahUtils";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahPassiveMode
 * (share/gc/shenandoah/shenandoahPassiveMode.hpp / shenandoahPassiveMode.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahPassiveMode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahPassiveMode;

impl ShenandoahPassiveMode {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahPassiveMode";
}
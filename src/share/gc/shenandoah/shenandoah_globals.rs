/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoah_globals
 * (share/gc/shenandoah/shenandoah_globals.hpp / shenandoah_globals.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoah_globals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahGlobals;

impl ShenandoahGlobals {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoah_globals";
}
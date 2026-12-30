/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahEvacOOMHandler
 * (share/gc/shenandoah/shenandoahEvacOOMHandler.hpp / shenandoahEvacOOMHandler.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahEvacOOMHandler.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahEvacOOMHandler;

impl ShenandoahEvacOOMHandler {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahEvacOOMHandler";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahController
 * (share/gc/shenandoah/shenandoahController.hpp / shenandoahController.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahController.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahController;

impl ShenandoahController {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahController";
}
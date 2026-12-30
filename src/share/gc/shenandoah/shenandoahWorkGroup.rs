/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahWorkGroup
 * (share/gc/shenandoah/shenandoahWorkGroup.hpp / shenandoahWorkGroup.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahWorkGroup.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahWorkGroup;

impl ShenandoahWorkGroup {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahWorkGroup";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahArguments
 * (share/gc/shenandoah/shenandoahArguments.hpp / shenandoahArguments.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahArguments.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahArguments;

impl ShenandoahArguments {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahArguments";
}
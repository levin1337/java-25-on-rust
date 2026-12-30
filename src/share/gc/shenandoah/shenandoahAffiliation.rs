/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahAffiliation
 * (share/gc/shenandoah/shenandoahAffiliation.hpp / shenandoahAffiliation.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahAffiliation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahAffiliation;

impl ShenandoahAffiliation {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahAffiliation";
}
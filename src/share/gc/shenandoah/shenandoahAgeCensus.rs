/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahAgeCensus
 * (share/gc/shenandoah/shenandoahAgeCensus.hpp / shenandoahAgeCensus.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahAgeCensus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahAgeCensus;

impl ShenandoahAgeCensus {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahAgeCensus";
}
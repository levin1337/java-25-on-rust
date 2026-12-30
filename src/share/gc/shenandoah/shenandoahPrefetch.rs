/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahPrefetch
 * (share/gc/shenandoah/shenandoahPrefetch.hpp / shenandoahPrefetch.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahPrefetch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahPrefetch;

impl ShenandoahPrefetch {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahPrefetch";
}
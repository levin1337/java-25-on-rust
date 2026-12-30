/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahCollectionSetPreselector
 * (share/gc/shenandoah/shenandoahCollectionSetPreselector.hpp / shenandoahCollectionSetPreselector.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahCollectionSetPreselector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahCollectionSetPreselector;

impl ShenandoahCollectionSetPreselector {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahCollectionSetPreselector";
}
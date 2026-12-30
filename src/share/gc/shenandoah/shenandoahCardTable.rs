/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahCardTable
 * (share/gc/shenandoah/shenandoahCardTable.hpp / shenandoahCardTable.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahCardTable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahCardTable;

impl ShenandoahCardTable {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahCardTable";
}
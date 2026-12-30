/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/vmStructs_shenandoah
 * (share/gc/shenandoah/vmStructs_shenandoah.hpp / vmStructs_shenandoah.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/vmStructs_shenandoah.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VmStructsShenandoah;

impl VmStructsShenandoah {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/vmStructs_shenandoah";
}
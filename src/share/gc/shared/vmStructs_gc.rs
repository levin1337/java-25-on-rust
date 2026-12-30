/*
 * Port of OpenJDK 25 HotSpot gc/shared/vmStructs_gc
 * (share/gc/shared/vmStructs_gc.hpp / vmStructs_gc.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/vmStructs_gc.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VmStructsGc;

impl VmStructsGc {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/vmStructs_gc";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/vmStructs_z
 * (share/gc/z/vmStructs_z.hpp / vmStructs_z.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/vmStructs_z.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VmStructsZ;

impl VmStructsZ {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/vmStructs_z";
}
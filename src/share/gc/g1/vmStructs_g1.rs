/*
 * Port of OpenJDK 25 HotSpot gc/g1/vmStructs_g1
 * (share/gc/g1/vmStructs_g1.hpp / vmStructs_g1.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/vmStructs_g1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VmStructsG1;

impl VmStructsG1 {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/vmStructs_g1";
}
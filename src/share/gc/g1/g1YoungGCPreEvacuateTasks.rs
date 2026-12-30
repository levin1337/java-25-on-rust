/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1YoungGCPreEvacuateTasks
 * (share/gc/g1/g1YoungGCPreEvacuateTasks.hpp / g1YoungGCPreEvacuateTasks.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1YoungGCPreEvacuateTasks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1YoungGCPreEvacuateTasks;

impl G1YoungGCPreEvacuateTasks {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1YoungGCPreEvacuateTasks";
}
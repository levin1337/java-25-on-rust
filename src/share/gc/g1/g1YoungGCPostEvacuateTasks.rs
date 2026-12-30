/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1YoungGCPostEvacuateTasks
 * (share/gc/g1/g1YoungGCPostEvacuateTasks.hpp / g1YoungGCPostEvacuateTasks.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1YoungGCPostEvacuateTasks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1YoungGCPostEvacuateTasks;

impl G1YoungGCPostEvacuateTasks {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1YoungGCPostEvacuateTasks";
}
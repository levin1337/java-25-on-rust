/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1FullGCResetMetadataTask
 * (share/gc/g1/g1FullGCResetMetadataTask.hpp / g1FullGCResetMetadataTask.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1FullGCResetMetadataTask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1FullGCResetMetadataTask;

impl G1FullGCResetMetadataTask {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1FullGCResetMetadataTask";
}
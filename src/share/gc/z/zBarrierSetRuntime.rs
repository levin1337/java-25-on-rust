/*
 * Port of OpenJDK 25 HotSpot gc/z/zBarrierSetRuntime
 * (share/gc/z/zBarrierSetRuntime.hpp / zBarrierSetRuntime.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zBarrierSetRuntime.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZBarrierSetRuntime;

impl ZBarrierSetRuntime {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zBarrierSetRuntime";
}
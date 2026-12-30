/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1BarrierSetRuntime
 * (share/gc/g1/g1BarrierSetRuntime.hpp / g1BarrierSetRuntime.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1BarrierSetRuntime.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1BarrierSetRuntime;

impl G1BarrierSetRuntime {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1BarrierSetRuntime";
}
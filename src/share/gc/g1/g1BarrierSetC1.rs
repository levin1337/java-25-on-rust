/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1BarrierSetC1
 * (share/gc/g1/g1BarrierSetC1.hpp / g1BarrierSetC1.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1BarrierSetC1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1BarrierSetC1;

impl G1BarrierSetC1 {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1BarrierSetC1";
}
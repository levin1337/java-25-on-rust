/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1BarrierSetC2
 * (share/gc/g1/g1BarrierSetC2.hpp / g1BarrierSetC2.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1BarrierSetC2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1BarrierSetC2;

impl G1BarrierSetC2 {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1BarrierSetC2";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shared/barrierSetC2
 * (share/gc/shared/barrierSetC2.hpp / barrierSetC2.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/barrierSetC2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BarrierSetC2;

impl BarrierSetC2 {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/barrierSetC2";
}
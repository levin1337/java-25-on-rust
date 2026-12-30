/*
 * Port of OpenJDK 25 HotSpot gc/shared/barrierSetC1
 * (share/gc/shared/barrierSetC1.hpp / barrierSetC1.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/barrierSetC1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BarrierSetC1;

impl BarrierSetC1 {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/barrierSetC1";
}
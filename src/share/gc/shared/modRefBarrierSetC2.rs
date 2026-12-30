/*
 * Port of OpenJDK 25 HotSpot gc/shared/modRefBarrierSetC2
 * (share/gc/shared/modRefBarrierSetC2.hpp / modRefBarrierSetC2.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/modRefBarrierSetC2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModRefBarrierSetC2;

impl ModRefBarrierSetC2 {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/modRefBarrierSetC2";
}
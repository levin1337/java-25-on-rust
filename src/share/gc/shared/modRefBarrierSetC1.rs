/*
 * Port of OpenJDK 25 HotSpot gc/shared/modRefBarrierSetC1
 * (share/gc/shared/modRefBarrierSetC1.hpp / modRefBarrierSetC1.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/modRefBarrierSetC1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModRefBarrierSetC1;

impl ModRefBarrierSetC1 {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/modRefBarrierSetC1";
}
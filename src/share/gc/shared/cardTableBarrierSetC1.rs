/*
 * Port of OpenJDK 25 HotSpot gc/shared/cardTableBarrierSetC1
 * (share/gc/shared/cardTableBarrierSetC1.hpp / cardTableBarrierSetC1.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/cardTableBarrierSetC1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardTableBarrierSetC1;

impl CardTableBarrierSetC1 {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/cardTableBarrierSetC1";
}
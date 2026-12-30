/*
 * Port of OpenJDK 25 HotSpot gc/shared/cardTableBarrierSetC2
 * (share/gc/shared/cardTableBarrierSetC2.hpp / cardTableBarrierSetC2.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/cardTableBarrierSetC2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardTableBarrierSetC2;

impl CardTableBarrierSetC2 {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/cardTableBarrierSetC2";
}
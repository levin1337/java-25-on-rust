/*
 * Port of OpenJDK 25 HotSpot gc/shared/cardTableBarrierSet
 * (share/gc/shared/cardTableBarrierSet.hpp / cardTableBarrierSet.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/cardTableBarrierSet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardTableBarrierSet;

impl CardTableBarrierSet {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/cardTableBarrierSet";
}
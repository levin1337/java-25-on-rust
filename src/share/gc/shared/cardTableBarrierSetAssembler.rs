/*
 * Port of OpenJDK 25 HotSpot gc/shared/cardTableBarrierSetAssembler
 * (share/gc/shared/cardTableBarrierSetAssembler.hpp / cardTableBarrierSetAssembler.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/cardTableBarrierSetAssembler.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardTableBarrierSetAssembler;

impl CardTableBarrierSetAssembler {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/cardTableBarrierSetAssembler";
}
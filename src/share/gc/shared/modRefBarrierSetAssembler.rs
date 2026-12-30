/*
 * Port of OpenJDK 25 HotSpot gc/shared/modRefBarrierSetAssembler
 * (share/gc/shared/modRefBarrierSetAssembler.hpp / modRefBarrierSetAssembler.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/modRefBarrierSetAssembler.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModRefBarrierSetAssembler;

impl ModRefBarrierSetAssembler {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/modRefBarrierSetAssembler";
}
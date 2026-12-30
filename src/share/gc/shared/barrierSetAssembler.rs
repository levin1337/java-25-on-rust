/*
 * Port of OpenJDK 25 HotSpot gc/shared/barrierSetAssembler
 * (share/gc/shared/barrierSetAssembler.hpp / barrierSetAssembler.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/barrierSetAssembler.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BarrierSetAssembler;

impl BarrierSetAssembler {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/barrierSetAssembler";
}
/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1BarrierSetAssembler
 * (share/gc/g1/g1BarrierSetAssembler.hpp / g1BarrierSetAssembler.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1BarrierSetAssembler.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1BarrierSetAssembler;

impl G1BarrierSetAssembler {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1BarrierSetAssembler";
}
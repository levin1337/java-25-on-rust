/*
 * Port of OpenJDK 25 HotSpot gc/z/zBarrierSetAssembler
 * (share/gc/z/zBarrierSetAssembler.hpp / zBarrierSetAssembler.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zBarrierSetAssembler.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZBarrierSetAssembler;

impl ZBarrierSetAssembler {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zBarrierSetAssembler";
}
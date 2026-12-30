/*
 * Port of OpenJDK 25 HotSpot gc/z/zBarrierSetC1
 * (share/gc/z/zBarrierSetC1.hpp / zBarrierSetC1.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zBarrierSetC1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZBarrierSetC1;

impl ZBarrierSetC1 {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zBarrierSetC1";
}
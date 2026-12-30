/*
 * Port of OpenJDK 25 HotSpot gc/z/zBarrierSetC2
 * (share/gc/z/zBarrierSetC2.hpp / zBarrierSetC2.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zBarrierSetC2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZBarrierSetC2;

impl ZBarrierSetC2 {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zBarrierSetC2";
}
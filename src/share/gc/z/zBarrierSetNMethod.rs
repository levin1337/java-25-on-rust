/*
 * Port of OpenJDK 25 HotSpot gc/z/zBarrierSetNMethod
 * (share/gc/z/zBarrierSetNMethod.hpp / zBarrierSetNMethod.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zBarrierSetNMethod.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZBarrierSetNMethod;

impl ZBarrierSetNMethod {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zBarrierSetNMethod";
}
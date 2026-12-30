/*
 * Port of OpenJDK 25 HotSpot gc/shared/barrierSetNMethod
 * (share/gc/shared/barrierSetNMethod.hpp / barrierSetNMethod.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/barrierSetNMethod.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BarrierSetNMethod;

impl BarrierSetNMethod {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/barrierSetNMethod";
}
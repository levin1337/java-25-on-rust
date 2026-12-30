/*
 * Port of OpenJDK 25 HotSpot gc/shared/accessBarrierSupport
 * (share/gc/shared/accessBarrierSupport.hpp / accessBarrierSupport.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/accessBarrierSupport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AccessBarrierSupport;

impl AccessBarrierSupport {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/accessBarrierSupport";
}
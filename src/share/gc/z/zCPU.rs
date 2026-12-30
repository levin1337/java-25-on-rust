/*
 * Port of OpenJDK 25 HotSpot gc/z/zCPU
 * (share/gc/z/zCPU.hpp / zCPU.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zCPU.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZCPU;

impl ZCPU {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zCPU";
}
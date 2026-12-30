/*
 * Port of OpenJDK 25 HotSpot gc/shared/barrierSetConfig
 * (share/gc/shared/barrierSetConfig.hpp / barrierSetConfig.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/barrierSetConfig.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BarrierSetConfig;

impl BarrierSetConfig {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/barrierSetConfig";
}
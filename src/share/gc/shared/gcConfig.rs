/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcConfig
 * (share/gc/shared/gcConfig.hpp / gcConfig.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcConfig.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcConfig;

impl GcConfig {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcConfig";
}
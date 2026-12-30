/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcConfiguration
 * (share/gc/shared/gcConfiguration.hpp / gcConfiguration.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcConfiguration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcConfiguration;

impl GcConfiguration {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcConfiguration";
}
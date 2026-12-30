/*
 * Port of OpenJDK 25 HotSpot gc/shared/stringDedupConfig
 * (share/gc/shared/stringDedupConfig.hpp / stringDedupConfig.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/stringDedupConfig.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StringDedupConfig;

impl StringDedupConfig {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/stringDedupConfig";
}
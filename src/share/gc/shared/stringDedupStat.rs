/*
 * Port of OpenJDK 25 HotSpot gc/shared/stringDedupStat
 * (share/gc/shared/stringDedupStat.hpp / stringDedupStat.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/stringDedupStat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StringDedupStat;

impl StringDedupStat {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/stringDedupStat";
}
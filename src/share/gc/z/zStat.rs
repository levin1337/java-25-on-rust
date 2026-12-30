/*
 * Port of OpenJDK 25 HotSpot gc/z/zStat
 * (share/gc/z/zStat.hpp / zStat.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zStat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZStat;

impl ZStat {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zStat";
}
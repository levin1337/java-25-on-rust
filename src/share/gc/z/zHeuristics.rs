/*
 * Port of OpenJDK 25 HotSpot gc/z/zHeuristics
 * (share/gc/z/zHeuristics.hpp / zHeuristics.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zHeuristics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZHeuristics;

impl ZHeuristics {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zHeuristics";
}
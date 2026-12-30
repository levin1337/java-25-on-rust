/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1ConcurrentRebuildAndScrub
 * (share/gc/g1/g1ConcurrentRebuildAndScrub.hpp / g1ConcurrentRebuildAndScrub.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1ConcurrentRebuildAndScrub.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1ConcurrentRebuildAndScrub;

impl G1ConcurrentRebuildAndScrub {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1ConcurrentRebuildAndScrub";
}
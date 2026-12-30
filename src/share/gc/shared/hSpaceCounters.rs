/*
 * Port of OpenJDK 25 HotSpot gc/shared/hSpaceCounters
 * (share/gc/shared/hSpaceCounters.hpp / hSpaceCounters.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/hSpaceCounters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HSpaceCounters;

impl HSpaceCounters {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/hSpaceCounters";
}
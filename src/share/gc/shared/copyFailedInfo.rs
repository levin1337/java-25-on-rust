/*
 * Port of OpenJDK 25 HotSpot gc/shared/copyFailedInfo
 * (share/gc/shared/copyFailedInfo.hpp / copyFailedInfo.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/copyFailedInfo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CopyFailedInfo;

impl CopyFailedInfo {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/copyFailedInfo";
}
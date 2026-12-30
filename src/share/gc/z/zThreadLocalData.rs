/*
 * Port of OpenJDK 25 HotSpot gc/z/zThreadLocalData
 * (share/gc/z/zThreadLocalData.hpp / zThreadLocalData.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zThreadLocalData.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZThreadLocalData;

impl ZThreadLocalData {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zThreadLocalData";
}
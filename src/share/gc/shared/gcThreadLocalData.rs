/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcThreadLocalData
 * (share/gc/shared/gcThreadLocalData.hpp / gcThreadLocalData.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcThreadLocalData.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcThreadLocalData;

impl GcThreadLocalData {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcThreadLocalData";
}
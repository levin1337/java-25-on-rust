/*
 * Port of OpenJDK 25 HotSpot gc/shared/stringDedupStorageUse
 * (share/gc/shared/stringDedupStorageUse.hpp / stringDedupStorageUse.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/stringDedupStorageUse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StringDedupStorageUse;

impl StringDedupStorageUse {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/stringDedupStorageUse";
}
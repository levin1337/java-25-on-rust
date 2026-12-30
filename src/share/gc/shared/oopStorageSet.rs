/*
 * Port of OpenJDK 25 HotSpot gc/shared/oopStorageSet
 * (share/gc/shared/oopStorageSet.hpp / oopStorageSet.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/oopStorageSet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OopStorageSet;

impl OopStorageSet {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/oopStorageSet";
}
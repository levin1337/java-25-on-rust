/*
 * Port of OpenJDK 25 HotSpot gc/shared/oopStorage
 * (share/gc/shared/oopStorage.hpp / oopStorage.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/oopStorage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OopStorage;

impl OopStorage {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/oopStorage";
}
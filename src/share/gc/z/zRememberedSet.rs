/*
 * Port of OpenJDK 25 HotSpot gc/z/zRememberedSet
 * (share/gc/z/zRememberedSet.hpp / zRememberedSet.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zRememberedSet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZRememberedSet;

impl ZRememberedSet {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zRememberedSet";
}
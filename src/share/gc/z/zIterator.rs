/*
 * Port of OpenJDK 25 HotSpot gc/z/zIterator
 * (share/gc/z/zIterator.hpp / zIterator.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zIterator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZIterator;

impl ZIterator {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zIterator";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/zHeapIterator
 * (share/gc/z/zHeapIterator.hpp / zHeapIterator.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zHeapIterator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZHeapIterator;

impl ZHeapIterator {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zHeapIterator";
}
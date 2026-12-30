/*
 * Port of OpenJDK 25 HotSpot gc/z/zRootsIterator
 * (share/gc/z/zRootsIterator.hpp / zRootsIterator.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zRootsIterator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZRootsIterator;

impl ZRootsIterator {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zRootsIterator";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/zHeap
 * (share/gc/z/zHeap.hpp / zHeap.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zHeap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZHeap;

impl ZHeap {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zHeap";
}
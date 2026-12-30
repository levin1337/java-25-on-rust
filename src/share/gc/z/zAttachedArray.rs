/*
 * Port of OpenJDK 25 HotSpot gc/z/zAttachedArray
 * (share/gc/z/zAttachedArray.hpp / zAttachedArray.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zAttachedArray.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZAttachedArray;

impl ZAttachedArray {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zAttachedArray";
}
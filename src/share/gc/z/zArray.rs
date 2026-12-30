/*
 * Port of OpenJDK 25 HotSpot gc/z/zArray
 * (share/gc/z/zArray.hpp / zArray.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zArray.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZArray;

impl ZArray {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zArray";
}
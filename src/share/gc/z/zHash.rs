/*
 * Port of OpenJDK 25 HotSpot gc/z/zHash
 * (share/gc/z/zHash.hpp / zHash.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zHash.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZHash;

impl ZHash {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zHash";
}
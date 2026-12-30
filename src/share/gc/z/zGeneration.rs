/*
 * Port of OpenJDK 25 HotSpot gc/z/zGeneration
 * (share/gc/z/zGeneration.hpp / zGeneration.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zGeneration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZGeneration;

impl ZGeneration {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zGeneration";
}
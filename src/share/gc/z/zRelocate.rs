/*
 * Port of OpenJDK 25 HotSpot gc/z/zRelocate
 * (share/gc/z/zRelocate.hpp / zRelocate.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zRelocate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZRelocate;

impl ZRelocate {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zRelocate";
}
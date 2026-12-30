/*
 * Port of OpenJDK 25 HotSpot gc/z/zUnload
 * (share/gc/z/zUnload.hpp / zUnload.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zUnload.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZUnload;

impl ZUnload {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zUnload";
}
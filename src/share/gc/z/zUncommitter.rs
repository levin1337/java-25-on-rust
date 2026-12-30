/*
 * Port of OpenJDK 25 HotSpot gc/z/zUncommitter
 * (share/gc/z/zUncommitter.hpp / zUncommitter.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zUncommitter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZUncommitter;

impl ZUncommitter {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zUncommitter";
}
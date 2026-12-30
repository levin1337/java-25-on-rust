/*
 * Port of OpenJDK 25 HotSpot gc/z/zStringDedup
 * (share/gc/z/zStringDedup.hpp / zStringDedup.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zStringDedup.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZStringDedup;

impl ZStringDedup {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zStringDedup";
}
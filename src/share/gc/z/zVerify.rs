/*
 * Port of OpenJDK 25 HotSpot gc/z/zVerify
 * (share/gc/z/zVerify.hpp / zVerify.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zVerify.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZVerify;

impl ZVerify {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zVerify";
}
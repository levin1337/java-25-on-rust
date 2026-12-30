/*
 * Port of OpenJDK 25 HotSpot gc/z/zDirector
 * (share/gc/z/zDirector.hpp / zDirector.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zDirector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZDirector;

impl ZDirector {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zDirector";
}
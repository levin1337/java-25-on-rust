/*
 * Port of OpenJDK 25 HotSpot gc/z/zStackWatermark
 * (share/gc/z/zStackWatermark.hpp / zStackWatermark.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zStackWatermark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZStackWatermark;

impl ZStackWatermark {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zStackWatermark";
}
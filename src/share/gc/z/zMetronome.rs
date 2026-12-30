/*
 * Port of OpenJDK 25 HotSpot gc/z/zMetronome
 * (share/gc/z/zMetronome.hpp / zMetronome.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zMetronome.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZMetronome;

impl ZMetronome {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zMetronome";
}
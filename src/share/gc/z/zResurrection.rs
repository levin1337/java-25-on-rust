/*
 * Port of OpenJDK 25 HotSpot gc/z/zResurrection
 * (share/gc/z/zResurrection.hpp / zResurrection.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zResurrection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZResurrection;

impl ZResurrection {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zResurrection";
}
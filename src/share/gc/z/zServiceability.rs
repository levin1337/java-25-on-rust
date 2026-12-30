/*
 * Port of OpenJDK 25 HotSpot gc/z/zServiceability
 * (share/gc/z/zServiceability.hpp / zServiceability.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zServiceability.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZServiceability;

impl ZServiceability {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zServiceability";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shared/space
 * (share/gc/shared/space.hpp / space.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/space.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Space;

impl Space {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/space";
}
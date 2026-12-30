/*
 * Port of OpenJDK 25 HotSpot gc/z/zNMethodTableIteration
 * (share/gc/z/zNMethodTableIteration.hpp / zNMethodTableIteration.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zNMethodTableIteration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZNMethodTableIteration;

impl ZNMethodTableIteration {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zNMethodTableIteration";
}
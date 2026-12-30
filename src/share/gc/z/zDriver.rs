/*
 * Port of OpenJDK 25 HotSpot gc/z/zDriver
 * (share/gc/z/zDriver.hpp / zDriver.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zDriver.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZDriver;

impl ZDriver {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zDriver";
}
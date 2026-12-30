/*
 * Port of OpenJDK 25 HotSpot gc/z/zMarkTerminate
 * (share/gc/z/zMarkTerminate.hpp / zMarkTerminate.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zMarkTerminate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZMarkTerminate;

impl ZMarkTerminate {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zMarkTerminate";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/zMarkingSMR
 * (share/gc/z/zMarkingSMR.hpp / zMarkingSMR.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zMarkingSMR.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZMarkingSMR;

impl ZMarkingSMR {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zMarkingSMR";
}
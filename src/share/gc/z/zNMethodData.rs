/*
 * Port of OpenJDK 25 HotSpot gc/z/zNMethodData
 * (share/gc/z/zNMethodData.hpp / zNMethodData.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zNMethodData.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZNMethodData;

impl ZNMethodData {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zNMethodData";
}
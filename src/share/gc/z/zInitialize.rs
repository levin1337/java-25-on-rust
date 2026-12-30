/*
 * Port of OpenJDK 25 HotSpot gc/z/zInitialize
 * (share/gc/z/zInitialize.hpp / zInitialize.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zInitialize.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZInitialize;

impl ZInitialize {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zInitialize";
}
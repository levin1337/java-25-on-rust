/*
 * Port of OpenJDK 25 HotSpot gc/z/zErrno
 * (share/gc/z/zErrno.hpp / zErrno.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zErrno.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZErrno;

impl ZErrno {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zErrno";
}
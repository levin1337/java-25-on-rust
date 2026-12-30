/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcLogPrecious
 * (share/gc/shared/gcLogPrecious.hpp / gcLogPrecious.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcLogPrecious.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcLogPrecious;

impl GcLogPrecious {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcLogPrecious";
}
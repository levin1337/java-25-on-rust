/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcName
 * (share/gc/shared/gcName.hpp / gcName.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcName.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcName;

impl GcName {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcName";
}
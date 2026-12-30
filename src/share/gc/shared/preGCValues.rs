/*
 * Port of OpenJDK 25 HotSpot gc/shared/preGCValues
 * (share/gc/shared/preGCValues.hpp / preGCValues.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/preGCValues.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PreGCValues;

impl PreGCValues {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/preGCValues";
}
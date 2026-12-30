/*
 * Port of OpenJDK 25 HotSpot gc/z/zTLABUsage
 * (share/gc/z/zTLABUsage.hpp / zTLABUsage.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zTLABUsage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZTLABUsage;

impl ZTLABUsage {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zTLABUsage";
}
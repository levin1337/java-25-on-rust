/*
 * Port of OpenJDK 25 HotSpot gc/shared/adaptiveSizePolicy
 * (share/gc/shared/adaptiveSizePolicy.hpp / adaptiveSizePolicy.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/adaptiveSizePolicy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AdaptiveSizePolicy;

impl AdaptiveSizePolicy {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/adaptiveSizePolicy";
}
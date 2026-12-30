/*
 * Port of OpenJDK 25 HotSpot gc/shared/softRefPolicy
 * (share/gc/shared/softRefPolicy.hpp / softRefPolicy.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/softRefPolicy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SoftRefPolicy;

impl SoftRefPolicy {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/softRefPolicy";
}
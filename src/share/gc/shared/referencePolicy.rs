/*
 * Port of OpenJDK 25 HotSpot gc/shared/referencePolicy
 * (share/gc/shared/referencePolicy.hpp / referencePolicy.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/referencePolicy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReferencePolicy;

impl ReferencePolicy {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/referencePolicy";
}
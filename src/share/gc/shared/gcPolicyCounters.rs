/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcPolicyCounters
 * (share/gc/shared/gcPolicyCounters.hpp / gcPolicyCounters.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcPolicyCounters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcPolicyCounters;

impl GcPolicyCounters {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcPolicyCounters";
}
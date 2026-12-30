/*
 * Port of OpenJDK 25 HotSpot gc/shared/modRefBarrierSet
 * (share/gc/shared/modRefBarrierSet.hpp / modRefBarrierSet.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/modRefBarrierSet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModRefBarrierSet;

impl ModRefBarrierSet {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/modRefBarrierSet";
}
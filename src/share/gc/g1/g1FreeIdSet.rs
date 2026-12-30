/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1FreeIdSet
 * (share/gc/g1/g1FreeIdSet.hpp / g1FreeIdSet.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1FreeIdSet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1FreeIdSet;

impl G1FreeIdSet {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1FreeIdSet";
}
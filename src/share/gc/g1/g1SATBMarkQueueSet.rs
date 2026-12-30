/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1SATBMarkQueueSet
 * (share/gc/g1/g1SATBMarkQueueSet.hpp / g1SATBMarkQueueSet.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1SATBMarkQueueSet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1SATBMarkQueueSet;

impl G1SATBMarkQueueSet {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1SATBMarkQueueSet";
}
/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1RedirtyCardsQueue
 * (share/gc/g1/g1RedirtyCardsQueue.hpp / g1RedirtyCardsQueue.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1RedirtyCardsQueue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1RedirtyCardsQueue;

impl G1RedirtyCardsQueue {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1RedirtyCardsQueue";
}
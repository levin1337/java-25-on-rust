/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1HeapRegionEventSender
 * (share/gc/g1/g1HeapRegionEventSender.hpp / g1HeapRegionEventSender.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1HeapRegionEventSender.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1HeapRegionEventSender;

impl G1HeapRegionEventSender {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1HeapRegionEventSender";
}
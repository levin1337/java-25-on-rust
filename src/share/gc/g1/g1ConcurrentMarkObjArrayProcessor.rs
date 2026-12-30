/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1ConcurrentMarkObjArrayProcessor
 * (share/gc/g1/g1ConcurrentMarkObjArrayProcessor.hpp / g1ConcurrentMarkObjArrayProcessor.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1ConcurrentMarkObjArrayProcessor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1ConcurrentMarkObjArrayProcessor;

impl G1ConcurrentMarkObjArrayProcessor {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1ConcurrentMarkObjArrayProcessor";
}
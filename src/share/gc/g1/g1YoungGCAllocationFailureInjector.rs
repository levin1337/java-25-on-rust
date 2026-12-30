/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1YoungGCAllocationFailureInjector
 * (share/gc/g1/g1YoungGCAllocationFailureInjector.hpp / g1YoungGCAllocationFailureInjector.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1YoungGCAllocationFailureInjector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1YoungGCAllocationFailureInjector;

impl G1YoungGCAllocationFailureInjector {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1YoungGCAllocationFailureInjector";
}
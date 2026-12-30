/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1HeapTransition
 * (share/gc/g1/g1HeapTransition.hpp / g1HeapTransition.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1HeapTransition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1HeapTransition;

impl G1HeapTransition {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1HeapTransition";
}
/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1CollectorState
 * (share/gc/g1/g1CollectorState.hpp / g1CollectorState.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1CollectorState.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1CollectorState;

impl G1CollectorState {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1CollectorState";
}
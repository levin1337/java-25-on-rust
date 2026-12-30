/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1ParScanThreadState
 * (share/gc/g1/g1ParScanThreadState.hpp / g1ParScanThreadState.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1ParScanThreadState.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1ParScanThreadState;

impl G1ParScanThreadState {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1ParScanThreadState";
}
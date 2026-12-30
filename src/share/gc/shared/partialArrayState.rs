/*
 * Port of OpenJDK 25 HotSpot gc/shared/partialArrayState
 * (share/gc/shared/partialArrayState.hpp / partialArrayState.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/partialArrayState.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PartialArrayState;

impl PartialArrayState {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/partialArrayState";
}
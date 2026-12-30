/*
 * Port of OpenJDK 25 HotSpot gc/shared/oopStorageParState
 * (share/gc/shared/oopStorageParState.hpp / oopStorageParState.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/oopStorageParState.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OopStorageParState;

impl OopStorageParState {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/oopStorageParState";
}
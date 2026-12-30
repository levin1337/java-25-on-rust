/*
 * Port of OpenJDK 25 HotSpot gc/shared/oopStorageSetParState
 * (share/gc/shared/oopStorageSetParState.hpp / oopStorageSetParState.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/oopStorageSetParState.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OopStorageSetParState;

impl OopStorageSetParState {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/oopStorageSetParState";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/zLock
 * (share/gc/z/zLock.hpp / zLock.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zLock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZLock;

impl ZLock {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zLock";
}
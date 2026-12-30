/*
 * Port of OpenJDK 25 HotSpot gc/shared/ptrQueue
 * (share/gc/shared/ptrQueue.hpp / ptrQueue.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/ptrQueue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PtrQueue;

impl PtrQueue {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/ptrQueue";
}
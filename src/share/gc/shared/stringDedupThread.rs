/*
 * Port of OpenJDK 25 HotSpot gc/shared/stringDedupThread
 * (share/gc/shared/stringDedupThread.hpp / stringDedupThread.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/stringDedupThread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StringDedupThread;

impl StringDedupThread {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/stringDedupThread";
}
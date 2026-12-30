/*
 * Port of OpenJDK 25 HotSpot gc/z/zThread
 * (share/gc/z/zThread.hpp / zThread.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zThread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZThread;

impl ZThread {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zThread";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/zBarrier
 * (share/gc/z/zBarrier.hpp / zBarrier.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zBarrier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZBarrier;

impl ZBarrier {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zBarrier";
}
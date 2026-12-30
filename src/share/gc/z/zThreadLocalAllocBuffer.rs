/*
 * Port of OpenJDK 25 HotSpot gc/z/zThreadLocalAllocBuffer
 * (share/gc/z/zThreadLocalAllocBuffer.hpp / zThreadLocalAllocBuffer.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zThreadLocalAllocBuffer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZThreadLocalAllocBuffer;

impl ZThreadLocalAllocBuffer {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zThreadLocalAllocBuffer";
}
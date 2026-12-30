/*
 * Port of OpenJDK 25 HotSpot gc/z/zMarkStack
 * (share/gc/z/zMarkStack.hpp / zMarkStack.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zMarkStack.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZMarkStack;

impl ZMarkStack {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zMarkStack";
}
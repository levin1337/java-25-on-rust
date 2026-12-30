/*
 * Port of OpenJDK 25 HotSpot gc/z/zMarkContext
 * (share/gc/z/zMarkContext.hpp / zMarkContext.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zMarkContext.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZMarkContext;

impl ZMarkContext {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zMarkContext";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shared/partialArraySplitter
 * (share/gc/shared/partialArraySplitter.hpp / partialArraySplitter.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/partialArraySplitter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PartialArraySplitter;

impl PartialArraySplitter {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/partialArraySplitter";
}
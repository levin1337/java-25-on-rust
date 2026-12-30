/*
 * Port of OpenJDK 25 HotSpot gc/shared/stringDedupProcessor
 * (share/gc/shared/stringDedupProcessor.hpp / stringDedupProcessor.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/stringDedupProcessor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StringDedupProcessor;

impl StringDedupProcessor {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/stringDedupProcessor";
}
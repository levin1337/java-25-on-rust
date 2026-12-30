/*
 * Port of OpenJDK 25 HotSpot gc/z/zReferenceProcessor
 * (share/gc/z/zReferenceProcessor.hpp / zReferenceProcessor.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zReferenceProcessor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZReferenceProcessor;

impl ZReferenceProcessor {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zReferenceProcessor";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shared/weakProcessor
 * (share/gc/shared/weakProcessor.hpp / weakProcessor.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/weakProcessor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WeakProcessor;

impl WeakProcessor {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/weakProcessor";
}
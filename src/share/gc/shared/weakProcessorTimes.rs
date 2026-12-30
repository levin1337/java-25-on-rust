/*
 * Port of OpenJDK 25 HotSpot gc/shared/weakProcessorTimes
 * (share/gc/shared/weakProcessorTimes.hpp / weakProcessorTimes.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/weakProcessorTimes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WeakProcessorTimes;

impl WeakProcessorTimes {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/weakProcessorTimes";
}
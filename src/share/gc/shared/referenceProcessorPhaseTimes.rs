/*
 * Port of OpenJDK 25 HotSpot gc/shared/referenceProcessorPhaseTimes
 * (share/gc/shared/referenceProcessorPhaseTimes.hpp / referenceProcessorPhaseTimes.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/referenceProcessorPhaseTimes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReferenceProcessorPhaseTimes;

impl ReferenceProcessorPhaseTimes {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/referenceProcessorPhaseTimes";
}
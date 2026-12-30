/*
 * Port of OpenJDK 25 HotSpot gc/shared/generationCounters
 * (share/gc/shared/generationCounters.hpp / generationCounters.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/generationCounters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GenerationCounters;

impl GenerationCounters {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/generationCounters";
}
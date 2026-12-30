/*
 * Port of OpenJDK 25 HotSpot gc/shared/parallelCleaning
 * (share/gc/shared/parallelCleaning.hpp / parallelCleaning.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/parallelCleaning.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ParallelCleaning;

impl ParallelCleaning {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/parallelCleaning";
}
/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1ParallelCleaning
 * (share/gc/g1/g1ParallelCleaning.hpp / g1ParallelCleaning.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1ParallelCleaning.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1ParallelCleaning;

impl G1ParallelCleaning {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1ParallelCleaning";
}
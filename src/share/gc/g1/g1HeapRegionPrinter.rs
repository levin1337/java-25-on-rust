/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1HeapRegionPrinter
 * (share/gc/g1/g1HeapRegionPrinter.hpp / g1HeapRegionPrinter.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1HeapRegionPrinter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1HeapRegionPrinter;

impl G1HeapRegionPrinter {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1HeapRegionPrinter";
}
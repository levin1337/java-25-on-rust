/*
 * Port of OpenJDK 25 HotSpot gc/z/zWeakRootsProcessor
 * (share/gc/z/zWeakRootsProcessor.hpp / zWeakRootsProcessor.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zWeakRootsProcessor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZWeakRootsProcessor;

impl ZWeakRootsProcessor {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zWeakRootsProcessor";
}
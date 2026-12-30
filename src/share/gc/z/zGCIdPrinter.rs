/*
 * Port of OpenJDK 25 HotSpot gc/z/zGCIdPrinter
 * (share/gc/z/zGCIdPrinter.hpp / zGCIdPrinter.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zGCIdPrinter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZGCIdPrinter;

impl ZGCIdPrinter {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zGCIdPrinter";
}
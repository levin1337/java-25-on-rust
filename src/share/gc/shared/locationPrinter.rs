/*
 * Port of OpenJDK 25 HotSpot gc/shared/locationPrinter
 * (share/gc/shared/locationPrinter.hpp / locationPrinter.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/locationPrinter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LocationPrinter;

impl LocationPrinter {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/locationPrinter";
}
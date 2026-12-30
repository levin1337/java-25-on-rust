/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1InitLogger
 * (share/gc/g1/g1InitLogger.hpp / g1InitLogger.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1InitLogger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1InitLogger;

impl G1InitLogger {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1InitLogger";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcInitLogger
 * (share/gc/shared/gcInitLogger.hpp / gcInitLogger.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcInitLogger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcInitLogger;

impl GcInitLogger {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcInitLogger";
}
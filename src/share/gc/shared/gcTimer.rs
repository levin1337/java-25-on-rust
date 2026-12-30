/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcTimer
 * (share/gc/shared/gcTimer.hpp / gcTimer.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcTimer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcTimer;

impl GcTimer {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcTimer";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcOverheadChecker
 * (share/gc/shared/gcOverheadChecker.hpp / gcOverheadChecker.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcOverheadChecker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcOverheadChecker;

impl GcOverheadChecker {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcOverheadChecker";
}
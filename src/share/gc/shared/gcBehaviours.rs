/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcBehaviours
 * (share/gc/shared/gcBehaviours.hpp / gcBehaviours.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcBehaviours.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcBehaviours;

impl GcBehaviours {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcBehaviours";
}
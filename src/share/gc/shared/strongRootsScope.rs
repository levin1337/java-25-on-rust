/*
 * Port of OpenJDK 25 HotSpot gc/shared/strongRootsScope
 * (share/gc/shared/strongRootsScope.hpp / strongRootsScope.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/strongRootsScope.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StrongRootsScope;

impl StrongRootsScope {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/strongRootsScope";
}
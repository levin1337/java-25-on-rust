/*
 * Port of OpenJDK 25 HotSpot gc/z/zBreakpoint
 * (share/gc/z/zBreakpoint.hpp / zBreakpoint.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zBreakpoint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZBreakpoint;

impl ZBreakpoint {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zBreakpoint";
}
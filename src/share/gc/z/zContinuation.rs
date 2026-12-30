/*
 * Port of OpenJDK 25 HotSpot gc/z/zContinuation
 * (share/gc/z/zContinuation.hpp / zContinuation.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zContinuation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZContinuation;

impl ZContinuation {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zContinuation";
}
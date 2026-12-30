/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1MonotonicArena
 * (share/gc/g1/g1MonotonicArena.hpp / g1MonotonicArena.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1MonotonicArena.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1MonotonicArena;

impl G1MonotonicArena {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1MonotonicArena";
}
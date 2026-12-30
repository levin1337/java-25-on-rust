/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1HeapVerifier
 * (share/gc/g1/g1HeapVerifier.hpp / g1HeapVerifier.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1HeapVerifier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1HeapVerifier;

impl G1HeapVerifier {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1HeapVerifier";
}
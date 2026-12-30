/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1CardTableEntryClosure
 * (share/gc/g1/g1CardTableEntryClosure.hpp / g1CardTableEntryClosure.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1CardTableEntryClosure.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1CardTableEntryClosure;

impl G1CardTableEntryClosure {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1CardTableEntryClosure";
}
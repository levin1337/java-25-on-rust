/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1NMethodClosure
 * (share/gc/g1/g1NMethodClosure.hpp / g1NMethodClosure.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1NMethodClosure.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1NMethodClosure;

impl G1NMethodClosure {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1NMethodClosure";
}
/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1PageBasedVirtualSpace
 * (share/gc/g1/g1PageBasedVirtualSpace.hpp / g1PageBasedVirtualSpace.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1PageBasedVirtualSpace.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1PageBasedVirtualSpace;

impl G1PageBasedVirtualSpace {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1PageBasedVirtualSpace";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/zIndexDistributor
 * (share/gc/z/zIndexDistributor.hpp / zIndexDistributor.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zIndexDistributor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZIndexDistributor;

impl ZIndexDistributor {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zIndexDistributor";
}
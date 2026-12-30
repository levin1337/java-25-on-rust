/*
 * Port of OpenJDK 25 HotSpot gc/z/zRelocationSet
 * (share/gc/z/zRelocationSet.hpp / zRelocationSet.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zRelocationSet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZRelocationSet;

impl ZRelocationSet {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zRelocationSet";
}
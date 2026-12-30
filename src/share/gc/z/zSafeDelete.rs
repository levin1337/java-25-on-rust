/*
 * Port of OpenJDK 25 HotSpot gc/z/zSafeDelete
 * (share/gc/z/zSafeDelete.hpp / zSafeDelete.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zSafeDelete.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZSafeDelete;

impl ZSafeDelete {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zSafeDelete";
}
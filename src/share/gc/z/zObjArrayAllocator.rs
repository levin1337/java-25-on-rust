/*
 * Port of OpenJDK 25 HotSpot gc/z/zObjArrayAllocator
 * (share/gc/z/zObjArrayAllocator.hpp / zObjArrayAllocator.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zObjArrayAllocator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZObjArrayAllocator;

impl ZObjArrayAllocator {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zObjArrayAllocator";
}
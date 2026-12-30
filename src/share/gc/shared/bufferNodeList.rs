/*
 * Port of OpenJDK 25 HotSpot gc/shared/bufferNodeList
 * (share/gc/shared/bufferNodeList.hpp / bufferNodeList.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/bufferNodeList.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferNodeList;

impl BufferNodeList {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/bufferNodeList";
}
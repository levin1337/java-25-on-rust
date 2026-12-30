/*
 * Port of OpenJDK 25 HotSpot gc/shared/bufferNode
 * (share/gc/shared/bufferNode.hpp / bufferNode.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/bufferNode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferNode;

impl BufferNode {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/bufferNode";
}
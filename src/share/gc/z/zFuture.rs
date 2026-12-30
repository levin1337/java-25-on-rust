/*
 * Port of OpenJDK 25 HotSpot gc/z/zFuture
 * (share/gc/z/zFuture.hpp / zFuture.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zFuture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZFuture;

impl ZFuture {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zFuture";
}
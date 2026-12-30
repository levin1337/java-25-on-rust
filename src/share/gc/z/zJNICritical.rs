/*
 * Port of OpenJDK 25 HotSpot gc/z/zJNICritical
 * (share/gc/z/zJNICritical.hpp / zJNICritical.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zJNICritical.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZJNICritical;

impl ZJNICritical {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zJNICritical";
}
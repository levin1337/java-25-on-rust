/*
 * Port of OpenJDK 25 HotSpot gc/z/zUncoloredRoot
 * (share/gc/z/zUncoloredRoot.hpp / zUncoloredRoot.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zUncoloredRoot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZUncoloredRoot;

impl ZUncoloredRoot {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zUncoloredRoot";
}
/*
 * Port of OpenJDK 25 HotSpot gc/z/zUtils
 * (share/gc/z/zUtils.hpp / zUtils.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zUtils.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZUtils;

impl ZUtils {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zUtils";
}
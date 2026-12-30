/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcUtil
 * (share/gc/shared/gcUtil.hpp / gcUtil.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcUtil.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcUtil;

impl GcUtil {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcUtil";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahSpaceInfo
 * (share/gc/shenandoah/shenandoahSpaceInfo.hpp / shenandoahSpaceInfo.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahSpaceInfo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahSpaceInfo;

impl ShenandoahSpaceInfo {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahSpaceInfo";
}
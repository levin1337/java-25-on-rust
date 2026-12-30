/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahMonitoringSupport
 * (share/gc/shenandoah/shenandoahMonitoringSupport.hpp / shenandoahMonitoringSupport.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahMonitoringSupport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahMonitoringSupport;

impl ShenandoahMonitoringSupport {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahMonitoringSupport";
}
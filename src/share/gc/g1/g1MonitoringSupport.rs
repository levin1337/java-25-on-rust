/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1MonitoringSupport
 * (share/gc/g1/g1MonitoringSupport.hpp / g1MonitoringSupport.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1MonitoringSupport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1MonitoringSupport;

impl G1MonitoringSupport {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1MonitoringSupport";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shared/referenceDiscoverer
 * (share/gc/shared/referenceDiscoverer.hpp / referenceDiscoverer.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/referenceDiscoverer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReferenceDiscoverer;

impl ReferenceDiscoverer {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/referenceDiscoverer";
}
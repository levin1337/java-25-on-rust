/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahAllocRequest
 * (share/gc/shenandoah/shenandoahAllocRequest.hpp / shenandoahAllocRequest.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahAllocRequest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahAllocRequest;

impl ShenandoahAllocRequest {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahAllocRequest";
}
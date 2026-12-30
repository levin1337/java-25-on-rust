/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahVerifier
 * (share/gc/shenandoah/shenandoahVerifier.hpp / shenandoahVerifier.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahVerifier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahVerifier;

impl ShenandoahVerifier {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahVerifier";
}
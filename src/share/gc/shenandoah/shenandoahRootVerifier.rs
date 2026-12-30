/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahRootVerifier
 * (share/gc/shenandoah/shenandoahRootVerifier.hpp / shenandoahRootVerifier.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahRootVerifier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahRootVerifier;

impl ShenandoahRootVerifier {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahRootVerifier";
}
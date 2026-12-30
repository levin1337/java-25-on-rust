/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahVMOperations
 * (share/gc/shenandoah/shenandoahVMOperations.hpp / shenandoahVMOperations.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahVMOperations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahVMOperations;

impl ShenandoahVMOperations {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahVMOperations";
}
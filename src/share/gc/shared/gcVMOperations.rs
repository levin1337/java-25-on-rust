/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcVMOperations
 * (share/gc/shared/gcVMOperations.hpp / gcVMOperations.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcVMOperations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcVMOperations;

impl GcVMOperations {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcVMOperations";
}
/*
 * Port of OpenJDK 25 HotSpot gc/shared/partialArrayTaskStepper
 * (share/gc/shared/partialArrayTaskStepper.hpp / partialArrayTaskStepper.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/partialArrayTaskStepper.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PartialArrayTaskStepper;

impl PartialArrayTaskStepper {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/partialArrayTaskStepper";
}
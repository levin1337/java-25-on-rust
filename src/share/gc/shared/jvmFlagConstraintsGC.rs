/*
 * Port of OpenJDK 25 HotSpot gc/shared/jvmFlagConstraintsGC
 * (share/gc/shared/jvmFlagConstraintsGC.hpp / jvmFlagConstraintsGC.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/jvmFlagConstraintsGC.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JvmFlagConstraintsGC;

impl JvmFlagConstraintsGC {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/jvmFlagConstraintsGC";
}
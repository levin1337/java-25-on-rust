/*
 * Port of OpenJDK 25 HotSpot gc/g1/jvmFlagConstraintsG1
 * (share/gc/g1/jvmFlagConstraintsG1.hpp / jvmFlagConstraintsG1.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/jvmFlagConstraintsG1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JvmFlagConstraintsG1;

impl JvmFlagConstraintsG1 {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/jvmFlagConstraintsG1";
}
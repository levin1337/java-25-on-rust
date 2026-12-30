/*
 * Port of OpenJDK 25 HotSpot gc/z/zNMethod
 * (share/gc/z/zNMethod.hpp / zNMethod.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zNMethod.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZNMethod;

impl ZNMethod {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zNMethod";
}
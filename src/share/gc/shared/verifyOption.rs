/*
 * Port of OpenJDK 25 HotSpot gc/shared/verifyOption
 * (share/gc/shared/verifyOption.hpp / verifyOption.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/verifyOption.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VerifyOption;

impl VerifyOption {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/verifyOption";
}
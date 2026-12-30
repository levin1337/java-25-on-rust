/*
 * Port of OpenJDK 25 HotSpot gc/z/zArguments
 * (share/gc/z/zArguments.hpp / zArguments.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zArguments.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZArguments;

impl ZArguments {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zArguments";
}
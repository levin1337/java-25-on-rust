/*
 * Port of OpenJDK 25 HotSpot gc/shared/genArguments
 * (share/gc/shared/genArguments.hpp / genArguments.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/genArguments.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GenArguments;

impl GenArguments {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/genArguments";
}
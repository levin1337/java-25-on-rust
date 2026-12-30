/*
 * Port of OpenJDK 25 HotSpot gc/shared/gcArguments
 * (share/gc/shared/gcArguments.hpp / gcArguments.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/gcArguments.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcArguments;

impl GcArguments {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/gcArguments";
}
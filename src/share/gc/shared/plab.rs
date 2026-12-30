/*
 * Port of OpenJDK 25 HotSpot gc/shared/plab
 * (share/gc/shared/plab.hpp / plab.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/plab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Plab;

impl Plab {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/plab";
}
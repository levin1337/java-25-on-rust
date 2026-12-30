/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1CollectionSetChooser
 * (share/gc/g1/g1CollectionSetChooser.hpp / g1CollectionSetChooser.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1CollectionSetChooser.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1CollectionSetChooser;

impl G1CollectionSetChooser {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1CollectionSetChooser";
}
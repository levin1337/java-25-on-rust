/*
 * Port of OpenJDK 25 HotSpot gc/z/zRelocationSetSelector
 * (share/gc/z/zRelocationSetSelector.hpp / zRelocationSetSelector.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zRelocationSetSelector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZRelocationSetSelector;

impl ZRelocationSetSelector {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zRelocationSetSelector";
}
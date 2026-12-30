/*
 * Port of OpenJDK 25 HotSpot gc/shared/spaceDecorator
 * (share/gc/shared/spaceDecorator.hpp / spaceDecorator.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/spaceDecorator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpaceDecorator;

impl SpaceDecorator {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/spaceDecorator";
}
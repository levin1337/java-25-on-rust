/*
 * Port of OpenJDK 25 HotSpot gc/z/zBitField
 * (share/gc/z/zBitField.hpp / zBitField.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/z/zBitField.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZBitField;

impl ZBitField {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/z/zBitField";
}
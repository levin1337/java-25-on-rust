/*
 * Port of OpenJDK 25 HotSpot PerfDataTypes (share/runtime/perfDataTypes.hpp)
 *
 * Common performance counter type enums (`PerfUnits`, `PerfVariability`,
 * `PerfDataType`, `PerfFlags`) and canonical HotSpot type aliases
 * (`PerfConstant`, `PerfCounter`, `PerfVariable`).
 */

pub use super::perfData::{
    PerfLongConstant as PerfConstant, PerfLongCounter as PerfCounter,
    PerfLongVariable as PerfVariable, PerfStringConstant, PerfStringVariable,
};

/// Units of measure for `PerfData` items (`PerfData::Units`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PerfUnits {
    None = 1,
    Bytes = 2,
    Ticks = 3,
    Events = 4,
    String = 5,
    Hertz = 6,
}

/// Variability classification for `PerfData` items (`PerfData::Variability`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PerfVariability {
    Constant = 1,
    Monotonic = 2,
    Variable = 3,
}

/// JVM basic type byte stored in `PerfDataEntry::data_type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PerfDataType {
    Byte = b'B',
    Boolean = b'Z',
    Long = b'J',
    Int = b'I',
    Short = b'S',
    Char = b'C',
    Double = b'D',
    Float = b'F',
    Void = b'V',
    Object = b'L',
    Array = b'[',
}

/// Flags bitmask stored in `PerfDataEntry::flags`.
pub mod perf_flags {
    pub const NONE: u8 = 0x00;
    pub const SUPPORTED: u8 = 0x01;
}

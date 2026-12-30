/*
 * Port of OpenJDK 25 HotSpot EnumIterator / EnumRange
 * (share/utilities/enumIterator.hpp)
 */

/// Typed integer range iterator mirroring HotSpot `EnumRange`.
#[derive(Clone, Copy, Debug)]
pub struct EnumRange {
    pub start: usize,
    pub end: usize,
}

impl EnumRange {
    pub const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    pub fn iter(self) -> std::ops::Range<usize> {
        self.start..self.end
    }
}

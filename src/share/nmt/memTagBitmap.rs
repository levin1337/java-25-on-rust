/*
 * Port of OpenJDK 25 HotSpot MemTagBitmap
 * (share/nmt/memTagBitmap.hpp)
 */

/// Compact bitset over HotSpot `MemTag` values (`MemTagBitmap`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemTagBitmap(u64);

impl MemTagBitmap {
    pub const fn empty() -> Self {
        Self(0)
    }

    pub const fn all() -> Self {
        Self(u64::MAX)
    }

    pub fn set(&mut self, tag_idx: u8) {
        if tag_idx < 64 {
            self.0 |= 1u64 << tag_idx;
        }
    }

    pub fn clear(&mut self, tag_idx: u8) {
        if tag_idx < 64 {
            self.0 &= !(1u64 << tag_idx);
        }
    }

    pub const fn contains(self, tag_idx: u8) -> bool {
        tag_idx < 64 && (self.0 & (1u64 << tag_idx)) != 0
    }
}

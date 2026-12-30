/*
 * Port of OpenJDK 25 HotSpot metaspace::CommitMask
 * (share/memory/metaspace/commitMask.hpp / commitMask.cpp)
 *
 * Granule bitmap tracking which 64KB commit granules within a VirtualSpaceNode
 * are currently committed (1 = committed, 0 = uncommitted).
 */

use crate::share::memory::allocation::{is_aligned, pointer_delta, MetaWord};
use crate::share::memory::metaspace::metaspaceSettings::Settings;

/// Bitmask storing one bit per commit granule covering `[base, base + word_size)`.
#[derive(Clone, Debug)]
pub struct CommitMask {
    base: *const MetaWord,
    word_size: usize,
    words_per_bit: usize,
    num_bits: usize,
    bits: Vec<u64>,
}

unsafe impl Send for CommitMask {}
unsafe impl Sync for CommitMask {}

impl CommitMask {
    /// Creates a new all-uncommitted `CommitMask` covering `[start, start + word_size)`.
    pub fn new(start: *const MetaWord, word_size: usize) -> Self {
        Self::with_granule(start, word_size, Settings::commit_granule_words())
    }

    /// Creates a `CommitMask` with an explicit granule size in words.
    pub fn with_granule(start: *const MetaWord, word_size: usize, words_per_bit: usize) -> Self {
        assert!(words_per_bit > 0 && words_per_bit.is_power_of_two());
        assert!(is_aligned(word_size, words_per_bit), "word_size must be granule-aligned");
        let num_bits = word_size / words_per_bit;
        let num_u64 = num_bits.div_ceil(64);
        Self {
            base: start,
            word_size,
            words_per_bit,
            num_bits,
            bits: vec![0u64; num_u64],
        }
    }

    #[inline]
    pub const fn base(&self) -> *const MetaWord {
        self.base
    }

    #[inline]
    pub const fn word_size(&self) -> usize {
        self.word_size
    }

    #[inline]
    pub const fn words_per_bit(&self) -> usize {
        self.words_per_bit
    }

    #[inline]
    pub const fn num_bits(&self) -> usize {
        self.num_bits
    }

    #[inline]
    fn bitno_for_address(&self, p: *const MetaWord) -> usize {
        assert!(
            (p as usize) >= (self.base as usize)
                && (p as usize) <= (self.base.wrapping_add(self.word_size) as usize),
            "CommitMask: address out of range"
        );
        let off = pointer_delta(p, self.base);
        off / self.words_per_bit
    }

    #[inline]
    fn at(&self, bitno: usize) -> bool {
        debug_assert!(bitno < self.num_bits);
        (self.bits[bitno / 64] & (1u64 << (bitno % 64))) != 0
    }

    #[inline]
    fn at_put(&mut self, bitno: usize, value: bool) {
        debug_assert!(bitno < self.num_bits);
        let word = &mut self.bits[bitno / 64];
        let mask = 1u64 << (bitno % 64);
        if value {
            *word |= mask;
        } else {
            *word &= !mask;
        }
    }

    fn count_one_bits_range(&self, b1: usize, b2: usize) -> usize {
        let mut count = 0usize;
        for b in b1..b2 {
            if self.at(b) {
                count += 1;
            }
        }
        count
    }

    /// Returns `true` if the granule containing `p` is committed.
    #[inline]
    pub fn is_committed_address(&self, p: *const MetaWord) -> bool {
        let bitno = self.bitno_for_address(p);
        self.at(bitno)
    }

    /// Returns the number of committed words in `[start, start + word_size)`.
    pub fn get_committed_size_in_range(&self, start: *const MetaWord, word_size: usize) -> usize {
        assert!(word_size > 0, "zero range");
        let b1 = self.bitno_for_address(start);
        let b2 = self.bitno_for_address(start.wrapping_add(word_size));
        self.count_one_bits_range(b1, b2) * self.words_per_bit
    }

    /// Returns total committed words across the entire mask.
    pub fn get_committed_size(&self) -> usize {
        let ones: usize = self.bits.iter().map(|w| w.count_ones() as usize).sum();
        ones * self.words_per_bit
    }

    /// Marks `[start, start + word_size)` as committed.
    /// Returns the number of words in that range that were *already* committed.
    pub fn mark_range_as_committed(&mut self, start: *const MetaWord, word_size: usize) -> usize {
        assert!(word_size > 0, "zero range");
        let b1 = self.bitno_for_address(start);
        let b2 = self.bitno_for_address(start.wrapping_add(word_size));
        if b1 == b2 {
            let was = self.at(b1);
            self.at_put(b1, true);
            return if was { self.words_per_bit } else { 0 };
        }
        let already = self.count_one_bits_range(b1, b2);
        for b in b1..b2 {
            self.at_put(b, true);
        }
        already * self.words_per_bit
    }

    /// Marks `[start, start + word_size)` as uncommitted.
    /// Returns the number of words in that range that were *already* uncommitted.
    pub fn mark_range_as_uncommitted(&mut self, start: *const MetaWord, word_size: usize) -> usize {
        assert!(word_size > 0, "zero range");
        let b1 = self.bitno_for_address(start);
        let b2 = self.bitno_for_address(start.wrapping_add(word_size));
        if b1 == b2 {
            let was = self.at(b1);
            self.at_put(b1, false);
            return if was { 0 } else { self.words_per_bit };
        }
        let ones = self.count_one_bits_range(b1, b2);
        let already_uncommitted = (b2 - b1) - ones;
        for b in b1..b2 {
            self.at_put(b, false);
        }
        already_uncommitted * self.words_per_bit
    }

    /// Verifies internal bitmap invariants.
    pub fn verify(&self) {
        assert_eq!(self.word_size, self.num_bits * self.words_per_bit);
        assert!(self.bits.len() * 64 >= self.num_bits);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commit_mask_granule_tracking() {
        let granule = 64usize;
        let total_words = granule * 16;
        let buf = vec![MetaWord(0); total_words];
        let base = buf.as_ptr();

        let mut mask = CommitMask::with_granule(base, total_words, granule);
        assert_eq!(mask.get_committed_size(), 0);
        assert!(!mask.is_committed_address(base));

        // Commit granules [2..6)
        let already = mask.mark_range_as_committed(base.wrapping_add(granule * 2), granule * 4);
        assert_eq!(already, 0);
        assert_eq!(mask.get_committed_size(), granule * 4);
        assert!(mask.is_committed_address(base.wrapping_add(granule * 2)));
        assert!(mask.is_committed_address(base.wrapping_add(granule * 5)));
        assert!(!mask.is_committed_address(base.wrapping_add(granule * 6)));

        // Overlapping commit [4..8) -> 2 granules already committed
        let already2 = mask.mark_range_as_committed(base.wrapping_add(granule * 4), granule * 4);
        assert_eq!(already2, granule * 2);
        assert_eq!(mask.get_committed_size(), granule * 6);

        // Uncommit [3..7) -> 0 granules already uncommitted
        let already_un =
            mask.mark_range_as_uncommitted(base.wrapping_add(granule * 3), granule * 4);
        assert_eq!(already_un, 0);
        assert_eq!(mask.get_committed_size(), granule * 2);
        mask.verify();
    }
}

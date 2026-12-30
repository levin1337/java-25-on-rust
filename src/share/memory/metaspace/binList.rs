/*
 * Port of OpenJDK 25 HotSpot metaspace::BinListImpl / BinList32
 * (share/memory/metaspace/binList.hpp)
 *
 * Segregated singly-linked free lists for small deallocated blocks (1..=32 MetaWords).
 * O(1) insertion, bitmask-accelerated closest-fit retrieval, debug canary verification.
 */

use crate::share::memory::allocation::MetaWord;
use crate::share::memory::metaspace::counters::MemRangeCounter;
use crate::share::memory::metaspace::metablock::MetaBlock;

#[repr(C)]
struct BinBlock {
    next: *mut BinBlock,
}

const CANARY: usize = 0xFFEE_FFEE;

/// Segregated small-block free list for word sizes `1..=NUM_LISTS` (HotSpot `BinListImpl`).
pub struct BinListImpl<const NUM_LISTS: usize> {
    blocks: [*mut BinBlock; NUM_LISTS],
    mask: u64,
    counter: MemRangeCounter,
}

unsafe impl<const NUM_LISTS: usize> Send for BinListImpl<NUM_LISTS> {}

impl<const NUM_LISTS: usize> Default for BinListImpl<NUM_LISTS> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const NUM_LISTS: usize> BinListImpl<NUM_LISTS> {
    pub const MIN_WORD_SIZE: usize = 1;
    pub const MAX_WORD_SIZE: usize = NUM_LISTS;

    pub const fn new() -> Self {
        assert!(NUM_LISTS > 0 && NUM_LISTS <= 64);
        Self {
            blocks: [std::ptr::null_mut(); NUM_LISTS],
            mask: 0,
            counter: MemRangeCounter::new(),
        }
    }

    #[inline]
    fn index_for_word_size(word_size: usize) -> usize {
        debug_assert!(
            word_size >= Self::MIN_WORD_SIZE && word_size <= Self::MAX_WORD_SIZE,
            "BinList: invalid word_size {word_size}"
        );
        word_size - Self::MIN_WORD_SIZE
    }

    #[inline]
    fn word_size_for_index(index: usize) -> usize {
        debug_assert!(index < NUM_LISTS);
        index + Self::MIN_WORD_SIZE
    }

    #[inline]
    fn index_for_next_non_empty_list(&self, index: usize) -> Option<usize> {
        let masked = self.mask >> index;
        if masked == 0 {
            return None;
        }
        let next = index + (masked.trailing_zeros() as usize);
        if next < NUM_LISTS {
            Some(next)
        } else {
            None
        }
    }

    #[inline]
    unsafe fn write_canary(p: *mut MetaWord, word_size: usize) {
        if word_size > 1 {
            unsafe {
                (p.add(word_size - 1) as *mut usize).write(CANARY);
            }
        }
    }

    #[inline]
    unsafe fn check_canary(b: *const BinBlock, word_size: usize) -> bool {
        if word_size == 1 {
            return true;
        }
        unsafe { ((b as *const usize).add(word_size - 1)).read() == CANARY }
    }

    /// Inserts a deallocated small `MetaBlock` into its exact-size bin.
    ///
    /// # Safety
    /// `mb.base()` must point to `mb.word_size()` writable, word-aligned `MetaWord`s.
    pub unsafe fn add_block(&mut self, mb: MetaBlock) {
        assert!(mb.is_nonempty(), "BinList: cannot add empty block");
        let word_size = mb.word_size();
        assert!(
            word_size >= Self::MIN_WORD_SIZE && word_size <= Self::MAX_WORD_SIZE,
            "BinList: block size {word_size} out of range"
        );
        let p = mb.base();
        #[cfg(debug_assertions)]
        unsafe {
            Self::write_canary(p, word_size);
        }
        let index = Self::index_for_word_size(word_size);
        let old_head = self.blocks[index];
        let new_head = p as *mut BinBlock;
        unsafe {
            new_head.write(BinBlock { next: old_head });
        }
        self.blocks[index] = new_head;
        self.mask |= 1u64 << index;
        self.counter.add(word_size);
    }

    /// Removes and returns the smallest available block with size >= `word_size`.
    /// Returns an empty `MetaBlock` if none fits.
    pub fn remove_block(&mut self, word_size: usize) -> MetaBlock {
        assert!(
            word_size >= Self::MIN_WORD_SIZE && word_size <= Self::MAX_WORD_SIZE,
            "BinList: invalid request size {word_size}"
        );
        let start_idx = Self::index_for_word_size(word_size);
        let Some(index) = self.index_for_next_non_empty_list(start_idx) else {
            return MetaBlock::empty();
        };
        let b = self.blocks[index];
        let real_word_size = Self::word_size_for_index(index);
        debug_assert!(!b.is_null());
        #[cfg(debug_assertions)]
        debug_assert!(unsafe { Self::check_canary(b, real_word_size) });

        let next = unsafe { (*b).next };
        self.blocks[index] = next;
        if next.is_null() {
            self.mask &= !(1u64 << index);
        }
        self.counter.sub(real_word_size);
        MetaBlock::new(b as *mut MetaWord, real_word_size)
    }

    #[inline]
    pub const fn count(&self) -> usize {
        self.counter.count()
    }

    #[inline]
    pub const fn total_size(&self) -> usize {
        self.counter.total_size()
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.counter.is_empty()
    }

    /// Verifies all bins, bitmask bits, canaries, and counters.
    pub fn verify(&self) {
        let mut local = MemRangeCounter::new();
        for i in 0..NUM_LISTS {
            let s = Self::word_size_for_index(i);
            let bit_set = (self.mask & (1u64 << i)) != 0;
            assert_eq!(bit_set, !self.blocks[i].is_null());
            let mut cur = self.blocks[i];
            let mut prev = std::ptr::null_mut();
            while !cur.is_null() {
                assert_ne!(cur, prev, "BinList cycle detected");
                #[cfg(debug_assertions)]
                assert!(unsafe { Self::check_canary(cur, s) }, "BinList canary corrupt");
                local.add(s);
                prev = cur;
                cur = unsafe { (*cur).next };
            }
        }
        local.check(&self.counter);
    }
}

/// Standard 32-bin segregated free list (HotSpot `BinList32`).
pub type BinList32 = BinListImpl<32>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bin_list_add_and_closest_fit_remove() {
        let mut backing = vec![MetaWord(0); 256];
        let base = backing.as_mut_ptr();
        let mut bins = BinList32::new();

        unsafe {
            bins.add_block(MetaBlock::new(base, 4));
            bins.add_block(MetaBlock::new(base.add(10), 12));
            bins.add_block(MetaBlock::new(base.add(30), 4));
        }

        assert_eq!(bins.count(), 3);
        assert_eq!(bins.total_size(), 20);
        bins.verify();

        // Request 3 -> closest fit is 4
        let b1 = bins.remove_block(3);
        assert_eq!(b1.word_size(), 4);
        assert_eq!(bins.count(), 2);

        // Request 5 -> closest fit is 12
        let b2 = bins.remove_block(5);
        assert_eq!(b2.word_size(), 12);
        assert_eq!(bins.count(), 1);

        // Request 13 -> none available
        let b3 = bins.remove_block(13);
        assert!(b3.is_empty());

        // Drain remaining block of size 4
        let b4 = bins.remove_block(4);
        assert_eq!(b4.word_size(), 4);
        assert!(bins.is_empty());
        bins.verify();
    }
}

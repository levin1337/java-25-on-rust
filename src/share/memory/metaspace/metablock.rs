/*
 * Port of OpenJDK 25 HotSpot metaspace::MetaBlock
 * (share/memory/metaspace/metablock.hpp / metablock.inline.hpp)
 *
 * Represents a raw contiguous block of MetaWords managed by FreeBlocks
 * (BinList / BlockTree) or allocated from a Metachunk.
 */

use crate::share::memory::allocation::MetaWord;

/// A contiguous block of `[base, base + word_size)` MetaWords (HotSpot `MetaBlock`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MetaBlock {
    base: *mut MetaWord,
    word_size: usize,
}

unsafe impl Send for MetaBlock {}
unsafe impl Sync for MetaBlock {}

impl Default for MetaBlock {
    fn default() -> Self {
        Self::empty()
    }
}

impl MetaBlock {
    #[inline]
    pub const fn empty() -> Self {
        Self {
            base: std::ptr::null_mut(),
            word_size: 0,
        }
    }

    #[inline]
    pub const fn new(base: *mut MetaWord, word_size: usize) -> Self {
        Self { base, word_size }
    }

    #[inline]
    pub const fn base(&self) -> *mut MetaWord {
        self.base
    }

    #[inline]
    pub const fn word_size(&self) -> usize {
        self.word_size
    }

    #[inline]
    pub fn end(&self) -> *mut MetaWord {
        self.base.wrapping_add(self.word_size)
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.base.is_null() || self.word_size == 0
    }

    #[inline]
    pub const fn is_nonempty(&self) -> bool {
        !self.is_empty()
    }

    #[inline]
    pub fn reset(&mut self) {
        self.base = std::ptr::null_mut();
        self.word_size = 0;
    }

    /// Shrinks `self` to `new_word_size` and returns the remaining tail as a new `MetaBlock`.
    pub fn split_off_tail(&mut self, new_word_size: usize) -> MetaBlock {
        assert!(
            new_word_size <= self.word_size,
            "MetaBlock::split_off_tail: new_word_size ({new_word_size}) > word_size ({})",
            self.word_size
        );
        let tail_size = self.word_size - new_word_size;
        if tail_size == 0 {
            return MetaBlock::empty();
        }
        let tail_base = self.base.wrapping_add(new_word_size);
        self.word_size = new_word_size;
        MetaBlock::new(tail_base, tail_size)
    }
}

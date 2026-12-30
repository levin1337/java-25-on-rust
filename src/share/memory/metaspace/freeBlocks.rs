/*
 * Port of OpenJDK 25 HotSpot metaspace::FreeBlocks
 * (share/memory/metaspace/freeBlocks.hpp / freeBlocks.cpp)
 *
 * Combines `BinList32` (small blocks <= 32 words) and `BlockTree` (larger blocks)
 * to manage deallocated metadata blocks within a `MetaspaceArena`.
 */

use crate::share::memory::metaspace::binList::BinList32;
use crate::share::memory::metaspace::blockTree::BlockTree;
use crate::share::memory::metaspace::metablock::MetaBlock;

/// Combined small-block (`BinList32`) + large-block (`BlockTree`) free list
/// (HotSpot `metaspace::FreeBlocks`).
pub struct FreeBlocks {
    small_blocks: BinList32,
    tree: BlockTree,
}

impl Default for FreeBlocks {
    fn default() -> Self {
        Self::new()
    }
}

impl FreeBlocks {
    pub const MIN_WORD_SIZE: usize = BinList32::MIN_WORD_SIZE;
    pub const MAX_SIZE_SMALL_BLOCKS: usize = BinList32::MAX_WORD_SIZE;

    pub const fn new() -> Self {
        Self {
            small_blocks: BinList32::new(),
            tree: BlockTree::new(),
        }
    }

    /// Adds a deallocated `MetaBlock` to either `BinList32` or `BlockTree`.
    ///
    /// # Safety
    /// `mb.base()` must point to `mb.word_size()` writable, word-aligned `MetaWord`s.
    pub unsafe fn add_block(&mut self, mb: MetaBlock) {
        if mb.is_empty() {
            return;
        }
        unsafe {
            if mb.word_size() <= Self::MAX_SIZE_SMALL_BLOCKS {
                self.small_blocks.add_block(mb);
            } else {
                self.tree.add_block(mb);
            }
        }
    }

    /// Removes a block of at least `requested_word_size` words, returning any
    /// leftover tail back into `self` if it is large enough to be managed.
    pub fn remove_block(&mut self, requested_word_size: usize) -> MetaBlock {
        let mut bl = if requested_word_size <= Self::MAX_SIZE_SMALL_BLOCKS {
            let b = self.small_blocks.remove_block(requested_word_size);
            if b.is_nonempty() {
                b
            } else {
                self.tree.remove_block(requested_word_size)
            }
        } else {
            self.tree.remove_block(requested_word_size)
        };

        if bl.is_nonempty() && bl.word_size() > requested_word_size {
            let tail = bl.split_off_tail(requested_word_size);
            if tail.is_nonempty() {
                unsafe {
                    self.add_block(tail);
                }
            }
        }
        bl
    }

    #[inline]
    pub const fn total_size(&self) -> usize {
        self.small_blocks.total_size() + self.tree.total_size()
    }

    #[inline]
    pub const fn count(&self) -> usize {
        self.small_blocks.count() + self.tree.count()
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.count() == 0
    }

    pub fn verify(&self) {
        self.small_blocks.verify();
        self.tree.verify();
    }
}

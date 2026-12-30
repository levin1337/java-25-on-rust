/*
 * Port of OpenJDK 25 HotSpot metaspace::BlockTree
 * (share/memory/metaspace/blockTree.hpp / blockTree.cpp)
 *
 * Intrusive Binary Search Tree for medium-to-large deallocated MetaBlocks.
 * Each unique `word_size` has at most one tree node; additional blocks of the
 * exact same size are stacked in a singly-linked list (`next`) beneath it.
 */

use crate::share::memory::allocation::{BYTES_PER_WORD, MetaWord};
use crate::share::memory::metaspace::chunklevel::MAX_CHUNK_WORD_SIZE;
use crate::share::memory::metaspace::counters::MemRangeCounter;
use crate::share::memory::metaspace::metablock::MetaBlock;

#[cfg(target_pointer_width = "64")]
const NODE_CANARY: usize = 0x4E4F_4445_4E4F_4445; // "NODENODE"
#[cfg(not(target_pointer_width = "64"))]
const NODE_CANARY: usize = 0x4E4F_4445; // "NODE"

#[repr(C)]
struct Node {
    canary: usize,
    parent: *mut Node,
    left: *mut Node,
    right: *mut Node,
    next: *mut Node,
    word_size: usize,
}

impl Node {
    fn valid(&self) -> bool {
        self.canary == NODE_CANARY
            && self.word_size >= BlockTree::MIN_WORD_SIZE
            && self.word_size <= MAX_CHUNK_WORD_SIZE
    }
}

/// Intrusive BST managing medium-to-large free MetaBlocks (HotSpot `BlockTree`).
pub struct BlockTree {
    root: *mut Node,
    counter: MemRangeCounter,
}

unsafe impl Send for BlockTree {}

impl Default for BlockTree {
    fn default() -> Self {
        Self::new()
    }
}

impl BlockTree {
    /// Minimum word size required to store an intrusive `Node` header.
    pub const MIN_WORD_SIZE: usize = std::mem::size_of::<Node>().div_ceil(BYTES_PER_WORD);

    pub const fn new() -> Self {
        Self {
            root: std::ptr::null_mut(),
            counter: MemRangeCounter::new(),
        }
    }

    #[inline]
    unsafe fn add_to_list(n: *mut Node, head: *mut Node) {
        unsafe {
            debug_assert_eq!((*head).word_size, (*n).word_size);
            (*n).next = (*head).next;
            (*head).next = n;
            (*n).left = std::ptr::null_mut();
            (*n).right = std::ptr::null_mut();
            (*n).parent = std::ptr::null_mut();
        }
    }

    #[inline]
    unsafe fn remove_from_list(head: *mut Node) -> *mut Node {
        unsafe {
            debug_assert!(!(*head).next.is_null());
            let n = (*head).next;
            (*head).next = (*n).next;
            n
        }
    }

    #[inline]
    unsafe fn set_left_child(p: *mut Node, c: *mut Node) {
        unsafe {
            (*p).left = c;
            if !c.is_null() {
                debug_assert!((*c).word_size < (*p).word_size);
                (*c).parent = p;
            }
        }
    }

    #[inline]
    unsafe fn set_right_child(p: *mut Node, c: *mut Node) {
        unsafe {
            (*p).right = c;
            if !c.is_null() {
                debug_assert!((*c).word_size > (*p).word_size);
                (*c).parent = p;
            }
        }
    }

    unsafe fn successor(n: *mut Node) -> *mut Node {
        unsafe {
            if !(*n).right.is_null() {
                let mut succ = (*n).right;
                while !(*succ).left.is_null() {
                    succ = (*succ).left;
                }
                succ
            } else {
                let mut succ = (*n).parent;
                let mut cur = n;
                while !succ.is_null() && cur == (*succ).right {
                    cur = succ;
                    succ = (*succ).parent;
                }
                succ
            }
        }
    }

    unsafe fn replace_node_in_parent(&mut self, child: *mut Node, replace: *mut Node) {
        unsafe {
            let parent = (*child).parent;
            if !parent.is_null() {
                if (*parent).left == child {
                    Self::set_left_child(parent, replace);
                } else {
                    Self::set_right_child(parent, replace);
                }
            } else {
                debug_assert_eq!(child, self.root);
                self.root = replace;
                if !replace.is_null() {
                    (*replace).parent = std::ptr::null_mut();
                }
            }
        }
    }

    unsafe fn insert_under(mut insertion_point: *mut Node, n: *mut Node) {
        unsafe {
            loop {
                debug_assert!((*insertion_point).valid());
                if (*n).word_size == (*insertion_point).word_size {
                    Self::add_to_list(n, insertion_point);
                    break;
                } else if (*n).word_size > (*insertion_point).word_size {
                    if (*insertion_point).right.is_null() {
                        Self::set_right_child(insertion_point, n);
                        break;
                    }
                    insertion_point = (*insertion_point).right;
                } else if (*insertion_point).left.is_null() {
                    Self::set_left_child(insertion_point, n);
                    break;
                } else {
                    insertion_point = (*insertion_point).left;
                }
            }
        }
    }

    unsafe fn find_closest_fit(mut n: *mut Node, s: usize) -> *mut Node {
        let mut best_match = std::ptr::null_mut();
        unsafe {
            while !n.is_null() {
                debug_assert!((*n).valid());
                if (*n).word_size >= s {
                    best_match = n;
                    if (*n).word_size == s {
                        break;
                    }
                    n = (*n).left;
                } else {
                    n = (*n).right;
                }
            }
        }
        best_match
    }

    unsafe fn remove_node_from_tree(&mut self, n: *mut Node) {
        unsafe {
            debug_assert!((*n).next.is_null());
            if (*n).left.is_null() && (*n).right.is_null() {
                self.replace_node_in_parent(n, std::ptr::null_mut());
            } else if (*n).left.is_null() {
                self.replace_node_in_parent(n, (*n).right);
            } else if (*n).right.is_null() {
                self.replace_node_in_parent(n, (*n).left);
            } else {
                let succ = Self::successor(n);
                debug_assert!(!succ.is_null() && (*succ).left.is_null());
                if (*succ).parent == n {
                    Self::set_left_child(succ, (*n).left);
                    self.replace_node_in_parent(n, succ);
                } else {
                    let succ_parent = (*succ).parent;
                    let succ_right = (*succ).right;
                    Self::set_left_child(succ_parent, succ_right);
                    Self::set_left_child(succ, (*n).left);
                    Self::set_right_child(succ, (*n).right);
                    self.replace_node_in_parent(n, succ);
                }
            }
            (*n).parent = std::ptr::null_mut();
            (*n).left = std::ptr::null_mut();
            (*n).right = std::ptr::null_mut();
        }
    }

    /// Adds a deallocated `MetaBlock` (with `word_size >= MIN_WORD_SIZE`) to the BST.
    ///
    /// # Safety
    /// `mb.base()` must point to `mb.word_size()` writable, word-aligned `MetaWord`s.
    pub unsafe fn add_block(&mut self, mb: MetaBlock) {
        assert!(mb.is_nonempty(), "BlockTree: cannot add empty block");
        let word_size = mb.word_size();
        assert!(
            word_size >= Self::MIN_WORD_SIZE,
            "BlockTree: block too small ({word_size} < {})",
            Self::MIN_WORD_SIZE
        );
        let n = mb.base() as *mut Node;
        unsafe {
            n.write(Node {
                canary: NODE_CANARY,
                parent: std::ptr::null_mut(),
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                next: std::ptr::null_mut(),
                word_size,
            });
            if self.root.is_null() {
                self.root = n;
            } else {
                Self::insert_under(self.root, n);
            }
        }
        self.counter.add(word_size);
    }

    /// Finds and removes the closest-fit block with size >= `word_size`.
    /// Returns an empty `MetaBlock` if no block fits.
    pub fn remove_block(&mut self, word_size: usize) -> MetaBlock {
        if self.root.is_null() {
            return MetaBlock::empty();
        }
        unsafe {
            let n = Self::find_closest_fit(self.root, word_size);
            if n.is_null() {
                return MetaBlock::empty();
            }
            let real_word_size = (*n).word_size;
            let result_node = if !(*n).next.is_null() {
                Self::remove_from_list(n)
            } else {
                self.remove_node_from_tree(n);
                n
            };
            self.counter.sub(real_word_size);
            MetaBlock::new(result_node as *mut MetaWord, real_word_size)
        }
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

    /// Verifies BST ordering, parent links, canaries, and counters.
    pub fn verify(&self) {
        let mut local = MemRangeCounter::new();
        if !self.root.is_null() {
            unsafe {
                assert!((*self.root).parent.is_null());
                Self::verify_subtree(self.root, 0, usize::MAX, &mut local);
            }
        }
        local.check(&self.counter);
    }

    unsafe fn verify_subtree(
        n: *const Node,
        min_exclusive: usize,
        max_exclusive: usize,
        counter: &mut MemRangeCounter,
    ) {
        unsafe {
            assert!((*n).valid(), "BlockTree: invalid node canary/size");
            let sz = (*n).word_size;
            assert!(sz > min_exclusive && sz < max_exclusive, "BlockTree: BST invariant violated");
            counter.add(sz);

            // Walk same-size list
            let mut dup = (*n).next;
            while !dup.is_null() {
                assert!((*dup).valid());
                assert_eq!((*dup).word_size, sz);
                assert!((*dup).left.is_null() && (*dup).right.is_null() && (*dup).parent.is_null());
                counter.add(sz);
                dup = (*dup).next;
            }

            if !(*n).left.is_null() {
                assert_eq!((*(*n).left).parent, n as *mut Node);
                Self::verify_subtree((*n).left, min_exclusive, sz, counter);
            }
            if !(*n).right.is_null() {
                assert_eq!((*(*n).right).parent, n as *mut Node);
                Self::verify_subtree((*n).right, sz, max_exclusive, counter);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_tree_insert_duplicate_and_closest_fit() {
        let mut buf = vec![MetaWord(0); 2048];
        let base = buf.as_mut_ptr();
        let mut tree = BlockTree::new();

        unsafe {
            tree.add_block(MetaBlock::new(base, 100));
            tree.add_block(MetaBlock::new(base.add(100), 50));
            tree.add_block(MetaBlock::new(base.add(150), 200));
            tree.add_block(MetaBlock::new(base.add(350), 100)); // duplicate size
            tree.add_block(MetaBlock::new(base.add(450), 75));
        }

        assert_eq!(tree.count(), 5);
        assert_eq!(tree.total_size(), 525);
        tree.verify();

        // Closest fit to 80 -> 100 (pops stacked duplicate first)
        let b1 = tree.remove_block(80);
        assert_eq!(b1.word_size(), 100);
        assert_eq!(tree.count(), 4);
        tree.verify();

        // Closest fit to 100 -> second 100 (removes root with 2 children)
        let b2 = tree.remove_block(100);
        assert_eq!(b2.word_size(), 100);
        assert_eq!(tree.count(), 3);
        tree.verify();

        // Request 250 -> none
        assert!(tree.remove_block(250).is_empty());

        // Drain rest
        assert_eq!(tree.remove_block(40).word_size(), 50);
        assert_eq!(tree.remove_block(60).word_size(), 75);
        assert_eq!(tree.remove_block(150).word_size(), 200);
        assert!(tree.is_empty());
        tree.verify();
    }
}

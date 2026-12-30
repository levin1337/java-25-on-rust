/*
 * Port of OpenJDK 25 HotSpot LockStack
 * (share/runtime/lockStack.hpp / lockStack.inline.hpp / lockStack.cpp)
 *
 * Java 25 Lightweight Locking per-thread lock stack (`CAPACITY = 8`).
 * Stores fast-locked object handles (`oop` represented as `usize`) in LIFO order
 * with support for recursive locking, O(N) arbitrary-position removal (for
 * inflation or unstructured unlock), and sentinel-guarded underflow safety.
 */

/// Bad oop sentinel placed conceptually below slot 0 (matches HotSpot `badOopVal`).
pub const BAD_OOP_SENTINEL: usize = 0xdead_beef_usize;

/// Per-thread fixed-capacity lock stack for Java 25 lightweight locking.
#[derive(Debug, Clone)]
pub struct LockStack {
    pub owner_thread_id: u64,
    top: usize,
    bad_oop_sentinel: usize,
    base: [usize; Self::CAPACITY],
}

impl LockStack {
    /// Fixed capacity matching HotSpot 25 `LockStack::CAPACITY = 8`.
    pub const CAPACITY: usize = 8;

    pub fn new(owner_thread_id: u64) -> Self {
        Self {
            owner_thread_id,
            top: 0,
            bad_oop_sentinel: BAD_OOP_SENTINEL,
            base: [0; Self::CAPACITY],
        }
    }

    #[inline]
    pub fn owner_thread_id(&self) -> u64 {
        self.owner_thread_id
    }

    #[inline]
    pub fn top(&self) -> usize {
        self.top
    }

    #[inline]
    pub fn bad_oop_sentinel(&self) -> usize {
        self.bad_oop_sentinel
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.top == 0
    }

    #[inline]
    pub fn is_full(&self) -> bool {
        self.top >= Self::CAPACITY
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.top
    }

    /// Pushes `oop` onto the top of the lock stack.
    /// Returns `false` if the lock stack is already full (caller must inflate oldest entry).
    #[inline]
    pub fn push(&mut self, oop: usize) -> bool {
        debug_assert!(oop != 0, "cannot push null oop onto LockStack");
        if self.is_full() {
            return false;
        }
        self.base[self.top] = oop;
        self.top += 1;
        true
    }

    /// Pops and returns the top `oop` from the lock stack.
    #[inline]
    pub fn pop(&mut self) -> Option<usize> {
        if self.is_empty() {
            return None;
        }
        self.top -= 1;
        let oop = self.base[self.top];
        self.base[self.top] = 0;
        Some(oop)
    }

    /// Returns the top (most recently pushed) `oop` without popping, or `None`.
    #[inline]
    pub fn peek_top(&self) -> Option<usize> {
        if self.is_empty() {
            None
        } else {
            Some(self.base[self.top - 1])
        }
    }

    /// Returns the oldest (bottom-most) `oop` on the lock stack (used when inflating to make room).
    #[inline]
    pub fn bottom(&self) -> Option<usize> {
        if self.is_empty() {
            None
        } else {
            Some(self.base[0])
        }
    }

    /// Tests whether `oop` is currently present on this lock stack.
    #[inline]
    pub fn contains(&self, oop: usize) -> bool {
        for i in (0..self.top).rev() {
            if self.base[i] == oop {
                return true;
            }
        }
        false
    }

    /// Counts how many times `oop` appears on this lock stack (recursion depth).
    #[inline]
    pub fn count(&self, oop: usize) -> usize {
        let mut n = 0;
        for i in 0..self.top {
            if self.base[i] == oop {
                n += 1;
            }
        }
        n
    }

    /// Returns true if `oop` is recursively locked (appears more than once).
    #[inline]
    pub fn is_recursive(&self, oop: usize) -> bool {
        self.count(oop) > 1
    }

    /// Attempts fast recursive re-entry when `oop` is already at the top of the lock stack.
    #[inline]
    pub fn try_recursive_enter(&mut self, oop: usize) -> bool {
        if self.is_full() {
            return false;
        }
        if self.top > 0 && self.base[self.top - 1] == oop {
            self.base[self.top] = oop;
            self.top += 1;
            return true;
        }
        false
    }

    /// Attempts fast recursive exit when `oop` is duplicated at the top two slots.
    #[inline]
    pub fn try_recursive_exit(&mut self, oop: usize) -> bool {
        if self.top >= 2 && self.base[self.top - 1] == oop && self.base[self.top - 2] == oop {
            self.top -= 1;
            self.base[self.top] = 0;
            return true;
        }
        false
    }

    /// Removes ALL occurrences of `oop` from any position in the lock stack, preserving order
    /// of remaining entries, and returns the number of entries removed (recursion count).
    pub fn remove(&mut self, oop: usize) -> usize {
        let mut write = 0;
        let mut removed = 0;
        for read in 0..self.top {
            if self.base[read] == oop {
                removed += 1;
            } else {
                self.base[write] = self.base[read];
                write += 1;
            }
        }
        for i in write..self.top {
            self.base[i] = 0;
        }
        self.top = write;
        removed
    }

    /// Removes a single occurrence of `oop` starting from the top (LIFO unlock).
    /// Returns `true` if found and removed.
    pub fn remove_one(&mut self, oop: usize) -> bool {
        for i in (0..self.top).rev() {
            if self.base[i] == oop {
                for j in i..(self.top - 1) {
                    self.base[j] = self.base[j + 1];
                }
                self.top -= 1;
                self.base[self.top] = 0;
                return true;
            }
        }
        false
    }

    /// Transfers all entries to `dst` or visits them (for GC root scanning / inflation).
    pub fn oops(&self) -> &[usize] {
        &self.base[..self.top]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_pop_contains_and_capacity() {
        let mut stack = LockStack::new(7);
        assert!(stack.is_empty());
        assert!(!stack.is_full());

        for i in 1..=LockStack::CAPACITY {
            assert!(stack.push(i * 0x100));
        }
        assert!(stack.is_full());
        assert!(!stack.push(0x9999));
        assert_eq!(stack.bottom(), Some(0x100));
        assert_eq!(stack.peek_top(), Some(LockStack::CAPACITY * 0x100));
        assert!(stack.contains(0x400));
        assert!(!stack.contains(0x9999));

        assert_eq!(stack.pop(), Some(LockStack::CAPACITY * 0x100));
        assert!(!stack.is_full());
    }

    #[test]
    fn test_recursive_enter_exit_and_arbitrary_remove() {
        let mut stack = LockStack::new(1);
        assert!(stack.push(0x1000));
        assert!(stack.try_recursive_enter(0x1000));
        assert!(stack.is_recursive(0x1000));
        assert_eq!(stack.count(0x1000), 2);

        assert!(stack.push(0x2000));
        // Remove all occurrences of 0x1000 from below 0x2000 (inflation path)
        assert_eq!(stack.remove(0x1000), 2);
        assert!(!stack.contains(0x1000));
        assert_eq!(stack.oops(), &[0x2000]);

        // Recursive exit when duplicated at top
        assert!(stack.try_recursive_enter(0x2000));
        assert!(stack.try_recursive_exit(0x2000));
        assert_eq!(stack.count(0x2000), 1);
        assert!(!stack.try_recursive_exit(0x2000));
    }
}

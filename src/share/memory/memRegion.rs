/*
 * Port of OpenJDK 25 HotSpot MemRegion (share/memory/memRegion.hpp / memRegion.cpp)
 *
 * Represents a contiguous half-open range of HeapWords [start, start + word_size).
 * Designed to be tiny and trivially copyable for pass-by-value semantics.
 */

use crate::share::memory::allocation::{pointer_delta, HeapWord, MemTag};

/// Contiguous region of address space measured in `HeapWord`s.
#[derive(Clone, Copy, Debug)]
pub struct MemRegion {
    start: *mut HeapWord,
    word_size: usize,
}

unsafe impl Send for MemRegion {}
unsafe impl Sync for MemRegion {}

impl Default for MemRegion {
    fn default() -> Self {
        Self::empty()
    }
}

impl PartialEq for MemRegion {
    fn eq(&self, other: &Self) -> bool {
        self.equals(*other)
    }
}

impl Eq for MemRegion {}

impl MemRegion {
    #[inline]
    pub const fn empty() -> Self {
        Self {
            start: std::ptr::null_mut(),
            word_size: 0,
        }
    }

    #[inline]
    pub const fn new(start: *mut HeapWord, word_size: usize) -> Self {
        Self { start, word_size }
    }

    #[inline]
    pub fn from_range(start: *mut HeapWord, end: *mut HeapWord) -> Self {
        assert!(end as usize >= start as usize, "MemRegion: end < start");
        let word_size = pointer_delta(end, start);
        Self { start, word_size }
    }

    #[inline]
    pub const fn start(&self) -> *mut HeapWord {
        self.start
    }

    #[inline]
    pub fn end(&self) -> *mut HeapWord {
        self.start.wrapping_add(self.word_size)
    }

    #[inline]
    pub fn last(&self) -> *mut HeapWord {
        assert!(self.word_size > 0, "MemRegion::last() on empty region");
        self.start.wrapping_add(self.word_size - 1)
    }

    #[inline]
    pub fn set_start(&mut self, start: *mut HeapWord) {
        self.start = start;
    }

    #[inline]
    pub fn set_end(&mut self, end: *mut HeapWord) {
        assert!(end as usize >= self.start as usize, "MemRegion::set_end: end < start");
        self.word_size = pointer_delta(end, self.start);
    }

    #[inline]
    pub fn set_word_size(&mut self, word_size: usize) {
        self.word_size = word_size;
    }

    #[inline]
    pub const fn word_size(&self) -> usize {
        self.word_size
    }

    #[inline]
    pub const fn byte_size(&self) -> usize {
        self.word_size * std::mem::size_of::<HeapWord>()
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.word_size == 0
    }

    #[inline]
    pub fn contains_region(&self, other: MemRegion) -> bool {
        (self.start as usize) <= (other.start as usize)
            && (self.end() as usize) >= (other.end() as usize)
    }

    #[inline]
    pub fn contains_addr(&self, addr: *const u8) -> bool {
        let a = addr as usize;
        a >= (self.start as usize) && a < (self.end() as usize)
    }

    #[inline]
    pub fn equals(&self, other: MemRegion) -> bool {
        (self.is_empty() && other.is_empty())
            || (self.start == other.start && self.end() == other.end())
    }

    /// Returns the intersection of `self` and `mr2` (or an empty `MemRegion` if disjoint).
    pub fn intersection(&self, mr2: MemRegion) -> MemRegion {
        let mut res = MemRegion::empty();
        let res_start = if (mr2.start() as usize) > (self.start() as usize) {
            mr2.start()
        } else {
            self.start()
        };
        let res_end = if (mr2.end() as usize) < (self.end() as usize) {
            mr2.end()
        } else {
            self.end()
        };
        if (res_start as usize) < (res_end as usize) {
            res.set_start(res_start);
            res.set_end(res_end);
        }
        res
    }

    /// Returns the union of `self` and `mr2`. Non-empty regions must overlap or be adjacent.
    pub fn union(&self, mr2: MemRegion) -> MemRegion {
        if self.is_empty() {
            return mr2;
        }
        if mr2.is_empty() {
            return *self;
        }
        let s1 = self.start() as usize;
        let e1 = self.end() as usize;
        let s2 = mr2.start() as usize;
        let e2 = mr2.end() as usize;
        assert!(
            e1 >= s2 && e2 >= s1,
            "MemRegion::union: regions do not overlap or touch"
        );
        let res_start = if s1 < s2 { self.start() } else { mr2.start() };
        let res_end = if e1 > e2 { self.end() } else { mr2.end() };
        MemRegion::from_range(res_start, res_end)
    }

    /// Returns `self \ mr2`. Panics if `mr2` is strictly interior to `self`
    /// (since the difference would be two disjoint regions).
    pub fn minus(&self, mr2: MemRegion) -> MemRegion {
        if mr2.is_empty() {
            return *self;
        }
        let s1 = self.start() as usize;
        let e1 = self.end() as usize;
        let s2 = mr2.start() as usize;
        let e2 = mr2.end() as usize;
        if e2 <= s1 || s2 >= e1 {
            return *self;
        }
        if s2 <= s1 {
            if e2 >= e1 {
                return MemRegion::empty();
            }
            return MemRegion::from_range(mr2.end(), self.end());
        }
        if e2 >= e1 {
            return MemRegion::from_range(self.start(), mr2.start());
        }
        panic!("MemRegion::minus: mr2 is strictly interior to self");
    }

    /// Creates a boxed slice of empty `MemRegion`s (HotSpot `MemRegion::create_array`).
    pub fn create_array(length: usize, _mem_tag: MemTag) -> Box<[MemRegion]> {
        vec![MemRegion::empty(); length].into_boxed_slice()
    }

    /// Destroys an array created by `create_array`.
    pub fn destroy_array(array: Box<[MemRegion]>) {
        drop(array);
    }
}

/// Closure for iterating over `MemRegion`s (HotSpot `MemRegionClosure`).
pub trait MemRegionClosure {
    fn do_mem_region(&mut self, mr: MemRegion);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mem_region_set_operations() {
        let mut buf = [HeapWord(0); 32];
        let base = buf.as_mut_ptr();
        let r1 = MemRegion::new(base, 16);
        let r2 = MemRegion::new(base.wrapping_add(8), 16);

        assert_eq!(r1.word_size(), 16);
        assert_eq!(r1.byte_size(), 16 * std::mem::size_of::<HeapWord>());
        assert!(r1.contains_addr(base.wrapping_add(4) as *const u8));
        assert!(!r1.contains_addr(base.wrapping_add(16) as *const u8));

        let inter = r1.intersection(r2);
        assert_eq!(inter.start(), base.wrapping_add(8));
        assert_eq!(inter.word_size(), 8);

        let uni = r1.union(r2);
        assert_eq!(uni.start(), base);
        assert_eq!(uni.word_size(), 24);

        let diff = r1.minus(r2);
        assert_eq!(diff.start(), base);
        assert_eq!(diff.word_size(), 8);

        let empty = r1.minus(uni);
        assert!(empty.is_empty());
        assert_eq!(empty, MemRegion::empty());
    }
}

/*
 * Port of OpenJDK 25 HotSpot metaspace::MetachunkList
 * (share/memory/metaspace/metachunkList.hpp / metachunkList.cpp)
 *
 * Intrusive singly-linked list of `Metachunk` headers (used by `MetaspaceArena`
 * to track its in-use chunks).
 */

use crate::share::memory::metaspace::counters::SizeCounter;
use crate::share::memory::metaspace::metachunk::Metachunk;

/// Intrusive list of `Metachunk`s (HotSpot `metaspace::MetachunkList`).
#[derive(Debug)]
pub struct MetachunkList {
    first: *mut Metachunk,
    num: SizeCounter,
}

unsafe impl Send for MetachunkList {}

impl Default for MetachunkList {
    fn default() -> Self {
        Self::new()
    }
}

impl MetachunkList {
    pub const fn new() -> Self {
        Self {
            first: std::ptr::null_mut(),
            num: SizeCounter::new(),
        }
    }

    #[inline]
    pub const fn first(&self) -> *mut Metachunk {
        self.first
    }

    #[inline]
    pub const fn count(&self) -> usize {
        self.num.get()
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.first.is_null()
    }

    /// Inserts `c` at the head of the list.
    ///
    /// # Safety
    /// `c` must be non-null and not currently linked into another list.
    pub unsafe fn add(&mut self, c: *mut Metachunk) {
        debug_assert!(!c.is_null());
        unsafe {
            debug_assert!((*c).next.is_null() && (*c).prev.is_null());
            (*c).next = self.first;
            if !self.first.is_null() {
                (*self.first).prev = c;
            }
            self.first = c;
        }
        self.num.increment();
    }

    /// Removes and returns the head chunk, or null if empty.
    pub fn remove_first(&mut self) -> *mut Metachunk {
        if self.first.is_null() {
            return std::ptr::null_mut();
        }
        unsafe {
            let c = self.first;
            self.first = (*c).next;
            if !self.first.is_null() {
                (*self.first).prev = std::ptr::null_mut();
            }
            (*c).next = std::ptr::null_mut();
            (*c).prev = std::ptr::null_mut();
            self.num.decrement();
            c
        }
    }

    /// Returns `true` if `c` is present in this list.
    pub fn contains(&self, c: *const Metachunk) -> bool {
        let mut cur = self.first;
        while !cur.is_null() {
            if cur as *const Metachunk == c {
                return true;
            }
            cur = unsafe { (*cur).next };
        }
        false
    }

    /// Total word size of all chunks in the list.
    pub fn calc_word_size(&self) -> usize {
        let mut sum = 0usize;
        let mut cur = self.first;
        while !cur.is_null() {
            unsafe {
                sum += (*cur).word_size();
                cur = (*cur).next;
            }
        }
        sum
    }

    /// Total committed word size of all chunks in the list.
    pub fn calc_committed_word_size(&self) -> usize {
        let mut sum = 0usize;
        let mut cur = self.first;
        while !cur.is_null() {
            unsafe {
                sum += (*cur).committed_words();
                cur = (*cur).next;
            }
        }
        sum
    }
}

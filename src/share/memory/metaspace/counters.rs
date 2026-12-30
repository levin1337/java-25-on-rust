/*
 * Port of OpenJDK 25 HotSpot metaspace counters
 * (share/memory/metaspace/counters.hpp)
 *
 * Non-atomic and atomic size/count counters and `MemRangeCounter`.
 */

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// Non-atomic `usize` counter (HotSpot `SizeCounter`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SizeCounter {
    val: usize,
}

impl SizeCounter {
    pub const fn new() -> Self {
        Self { val: 0 }
    }

    #[inline]
    pub const fn get(&self) -> usize {
        self.val
    }

    #[inline]
    pub fn increment(&mut self) {
        self.val = self.val.saturating_add(1);
    }

    #[inline]
    pub fn decrement(&mut self) {
        debug_assert!(self.val >= 1, "SizeCounter underflow");
        self.val = self.val.saturating_sub(1);
    }

    #[inline]
    pub fn increment_by(&mut self, v: usize) {
        self.val = self.val.saturating_add(v);
    }

    #[inline]
    pub fn decrement_by(&mut self, v: usize) {
        debug_assert!(self.val >= v, "SizeCounter underflow ({} < {v})", self.val);
        self.val = self.val.saturating_sub(v);
    }

    #[inline]
    pub fn reset(&mut self) {
        self.val = 0;
    }
}

/// Atomic `usize` counter (HotSpot `SizeAtomicCounter`).
#[derive(Debug, Default)]
pub struct SizeAtomicCounter {
    val: AtomicUsize,
}

impl SizeAtomicCounter {
    pub const fn new() -> Self {
        Self {
            val: AtomicUsize::new(0),
        }
    }

    #[inline]
    pub fn get(&self) -> usize {
        self.val.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn increment(&self) {
        self.val.fetch_add(1, Ordering::Relaxed);
    }

    #[inline]
    pub fn decrement(&self) {
        self.val.fetch_sub(1, Ordering::Relaxed);
    }

    #[inline]
    pub fn increment_by(&self, v: usize) {
        self.val.fetch_add(v, Ordering::Relaxed);
    }

    #[inline]
    pub fn decrement_by(&self, v: usize) {
        self.val.fetch_sub(v, Ordering::Relaxed);
    }

    #[inline]
    pub fn set(&self, v: usize) {
        self.val.store(v, Ordering::Relaxed);
    }
}

/// Atomic `u64` counter (HotSpot `IntAtomicCounter` / `uint64_t` stats).
#[derive(Debug, Default)]
pub struct IntAtomicCounter {
    val: AtomicU64,
}

impl IntAtomicCounter {
    pub const fn new() -> Self {
        Self {
            val: AtomicU64::new(0),
        }
    }

    #[inline]
    pub fn get(&self) -> u64 {
        self.val.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn increment(&self) {
        self.val.fetch_add(1, Ordering::Relaxed);
    }

    #[inline]
    pub fn increment_by(&self, v: u64) {
        self.val.fetch_add(v, Ordering::Relaxed);
    }

    #[inline]
    pub fn decrement(&self) {
        self.val.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Tracks both number of memory ranges (blocks/chunks) and their total word size
/// (HotSpot `MemRangeCounter`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemRangeCounter {
    count: usize,
    total_size: usize,
}

impl MemRangeCounter {
    pub const fn new() -> Self {
        Self {
            count: 0,
            total_size: 0,
        }
    }

    #[inline]
    pub fn add(&mut self, word_size: usize) {
        self.count += 1;
        self.total_size += word_size;
    }

    #[inline]
    pub fn sub(&mut self, word_size: usize) {
        debug_assert!(self.count >= 1, "MemRangeCounter count underflow");
        debug_assert!(
            self.total_size >= word_size,
            "MemRangeCounter total_size underflow"
        );
        self.count -= 1;
        self.total_size -= word_size;
    }

    #[inline]
    pub const fn count(&self) -> usize {
        self.count
    }

    #[inline]
    pub const fn total_size(&self) -> usize {
        self.total_size
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    #[inline]
    pub fn reset(&mut self) {
        self.count = 0;
        self.total_size = 0;
    }

    #[inline]
    pub fn check(&self, other: &Self) {
        debug_assert_eq!(self.count, other.count, "MemRangeCounter count mismatch");
        debug_assert_eq!(
            self.total_size, other.total_size,
            "MemRangeCounter total_size mismatch"
        );
    }
}

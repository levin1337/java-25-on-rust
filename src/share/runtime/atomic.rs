/*
 * Port of OpenJDK 25 HotSpot Atomic (share/runtime/atomic.hpp)
 *
 * Provides HotSpot-style atomic memory operations (`load`, `load_acquire`,
 * `store`, `release_store`, `release_store_fence`, `add`, `sub`, `xchg`,
 * `cmpxchg`) with `AtomicMemoryOrder` semantics.
 */

use std::sync::atomic::{
    AtomicI32, AtomicI64, AtomicIsize, AtomicPtr, AtomicU32, AtomicU64, AtomicUsize, Ordering, fence,
};

/// Memory ordering modes mirroring HotSpot's `atomic_memory_order`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum AtomicMemoryOrder {
    /// Full two-way memory barrier (default in HotSpot for RMW ops).
    Conservative = 8,
    /// Relaxed atomicity without ordering guarantees.
    Relaxed = 0,
    /// Acquire barrier after the operation.
    Acquire = 2,
    /// Release barrier before the operation.
    Release = 3,
    /// Acquire + Release barriers.
    AcqRel = 4,
}

impl AtomicMemoryOrder {
    #[inline]
    pub const fn to_std_ordering(self) -> Ordering {
        match self {
            Self::Conservative => Ordering::SeqCst,
            Self::Relaxed => Ordering::Relaxed,
            Self::Acquire => Ordering::Acquire,
            Self::Release => Ordering::Release,
            Self::AcqRel => Ordering::AcqRel,
        }
    }

    #[inline]
    pub const fn to_failure_ordering(self) -> Ordering {
        match self {
            Self::Conservative => Ordering::SeqCst,
            Self::Relaxed | Self::Release => Ordering::Relaxed,
            Self::Acquire | Self::AcqRel => Ordering::Acquire,
        }
    }
}

pub struct Atomic;

impl Atomic {
    #[inline]
    pub fn load_usize(atom: &AtomicUsize) -> usize {
        atom.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn load_acquire_usize(atom: &AtomicUsize) -> usize {
        atom.load(Ordering::Acquire)
    }

    #[inline]
    pub fn store_usize(atom: &AtomicUsize, val: usize) {
        atom.store(val, Ordering::Relaxed);
    }

    #[inline]
    pub fn release_store_usize(atom: &AtomicUsize, val: usize) {
        atom.store(val, Ordering::Release);
    }

    #[inline]
    pub fn release_store_fence_usize(atom: &AtomicUsize, val: usize) {
        atom.store(val, Ordering::SeqCst);
        fence(Ordering::SeqCst);
    }

    #[inline]
    pub fn add_usize(atom: &AtomicUsize, delta: usize, order: AtomicMemoryOrder) -> usize {
        atom.fetch_add(delta, order.to_std_ordering()).wrapping_add(delta)
    }

    #[inline]
    pub fn sub_usize(atom: &AtomicUsize, delta: usize, order: AtomicMemoryOrder) -> usize {
        atom.fetch_sub(delta, order.to_std_ordering()).wrapping_sub(delta)
    }

    #[inline]
    pub fn xchg_usize(atom: &AtomicUsize, new_val: usize, order: AtomicMemoryOrder) -> usize {
        atom.swap(new_val, order.to_std_ordering())
    }

    /// Returns the previous value (matching HotSpot's `Atomic::cmpxchg` convention).
    #[inline]
    pub fn cmpxchg_usize(
        atom: &AtomicUsize,
        compare_val: usize,
        exchange_val: usize,
        order: AtomicMemoryOrder,
    ) -> usize {
        match atom.compare_exchange(
            compare_val,
            exchange_val,
            order.to_std_ordering(),
            order.to_failure_ordering(),
        ) {
            Ok(prev) | Err(prev) => prev,
        }
    }

    #[inline]
    pub fn load_u64(atom: &AtomicU64) -> u64 {
        atom.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn load_acquire_u64(atom: &AtomicU64) -> u64 {
        atom.load(Ordering::Acquire)
    }

    #[inline]
    pub fn release_store_u64(atom: &AtomicU64, val: u64) {
        atom.store(val, Ordering::Release);
    }

    #[inline]
    pub fn cmpxchg_u64(
        atom: &AtomicU64,
        compare_val: u64,
        exchange_val: u64,
        order: AtomicMemoryOrder,
    ) -> u64 {
        match atom.compare_exchange(
            compare_val,
            exchange_val,
            order.to_std_ordering(),
            order.to_failure_ordering(),
        ) {
            Ok(prev) | Err(prev) => prev,
        }
    }

    #[inline]
    pub fn load_i32(atom: &AtomicI32) -> i32 {
        atom.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn load_acquire_i32(atom: &AtomicI32) -> i32 {
        atom.load(Ordering::Acquire)
    }

    #[inline]
    pub fn release_store_i32(atom: &AtomicI32, val: i32) {
        atom.store(val, Ordering::Release);
    }

    #[inline]
    pub fn add_i32(atom: &AtomicI32, delta: i32, order: AtomicMemoryOrder) -> i32 {
        atom.fetch_add(delta, order.to_std_ordering()).wrapping_add(delta)
    }

    #[inline]
    pub fn cmpxchg_i32(
        atom: &AtomicI32,
        compare_val: i32,
        exchange_val: i32,
        order: AtomicMemoryOrder,
    ) -> i32 {
        match atom.compare_exchange(
            compare_val,
            exchange_val,
            order.to_std_ordering(),
            order.to_failure_ordering(),
        ) {
            Ok(prev) | Err(prev) => prev,
        }
    }

    #[inline]
    pub fn load_u32(atom: &AtomicU32) -> u32 {
        atom.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn load_i64(atom: &AtomicI64) -> i64 {
        atom.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn load_isize(atom: &AtomicIsize) -> isize {
        atom.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn load_ptr<T>(atom: &AtomicPtr<T>) -> *mut T {
        atom.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn load_acquire_ptr<T>(atom: &AtomicPtr<T>) -> *mut T {
        atom.load(Ordering::Acquire)
    }

    #[inline]
    pub fn release_store_ptr<T>(atom: &AtomicPtr<T>, val: *mut T) {
        atom.store(val, Ordering::Release);
    }

    #[inline]
    pub fn cmpxchg_ptr<T>(
        atom: &AtomicPtr<T>,
        compare_val: *mut T,
        exchange_val: *mut T,
        order: AtomicMemoryOrder,
    ) -> *mut T {
        match atom.compare_exchange(
            compare_val,
            exchange_val,
            order.to_std_ordering(),
            order.to_failure_ordering(),
        ) {
            Ok(prev) | Err(prev) => prev,
        }
    }
}

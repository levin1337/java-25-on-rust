/*
 * Port of OpenJDK 25 HotSpot AccessBackend (share/oops/accessBackend.hpp, accessBackend.inline.hpp)
 *
 * Implements `BarrierType`, `RAW_DECORATOR_MASK`, and `RawAccessBarrier` for
 * memory-ordered load, store, cmpxchg, and xchg operations over atomic slots
 * and raw pointers.
 */

use super::accessDecorators::{
    ARRAYCOPY_DECORATOR_MASK, DecoratorSet, INTERNAL_DECORATOR_MASK, IS_NOT_NULL, MO_ACQUIRE,
    MO_DECORATOR_MASK, MO_RELAXED, MO_RELEASE, MO_SEQ_CST, MO_UNORDERED, has_decorator,
};
use std::sync::atomic::{AtomicI32, AtomicI64, AtomicU32, AtomicU64, AtomicUsize, Ordering};

/// Access barrier dispatch kinds (`AccessInternal::BarrierType`).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BarrierType {
    Store,
    StoreAt,
    Load,
    LoadAt,
    AtomicCmpxchg,
    AtomicCmpxchgAt,
    AtomicXchg,
    AtomicXchgAt,
    Arraycopy,
    Clone,
}

/// Mask of decorators relevant to the raw access layer (`RAW_DECORATOR_MASK`).
pub const RAW_DECORATOR_MASK: DecoratorSet =
    INTERNAL_DECORATOR_MASK | MO_DECORATOR_MASK | ARRAYCOPY_DECORATOR_MASK | IS_NOT_NULL;

/// Translates HotSpot load memory-ordering decorators to Rust `Ordering`.
#[inline]
pub const fn load_ordering(decorators: DecoratorSet) -> Ordering {
    if has_decorator(decorators, MO_SEQ_CST) {
        Ordering::SeqCst
    } else if has_decorator(decorators, MO_ACQUIRE) {
        Ordering::Acquire
    } else {
        Ordering::Relaxed
    }
}

/// Translates HotSpot store memory-ordering decorators to Rust `Ordering`.
#[inline]
pub const fn store_ordering(decorators: DecoratorSet) -> Ordering {
    if has_decorator(decorators, MO_SEQ_CST) {
        Ordering::SeqCst
    } else if has_decorator(decorators, MO_RELEASE) {
        Ordering::Release
    } else {
        Ordering::Relaxed
    }
}

/// Translates HotSpot RMW (cmpxchg/xchg) memory-ordering decorators to Rust `Ordering`.
#[inline]
pub const fn rmw_ordering(decorators: DecoratorSet) -> Ordering {
    if has_decorator(decorators, MO_SEQ_CST) {
        Ordering::SeqCst
    } else if has_decorator(decorators, MO_RELAXED) || has_decorator(decorators, MO_UNORDERED) {
        Ordering::Relaxed
    } else {
        Ordering::SeqCst
    }
}

/// Trait for atomic storage cells supported by `RawAccessBarrier`.
pub trait AtomicCell {
    type Value: Copy + Eq;

    fn load_ordered(&self, ordering: Ordering) -> Self::Value;
    fn store_ordered(&self, value: Self::Value, ordering: Ordering);
    fn cmpxchg_ordered(
        &self,
        compare_value: Self::Value,
        new_value: Self::Value,
        ordering: Ordering,
    ) -> Self::Value;
    fn xchg_ordered(&self, new_value: Self::Value, ordering: Ordering) -> Self::Value;
}

macro_rules! impl_atomic_cell {
    ($atomic:ty, $val:ty) => {
        impl AtomicCell for $atomic {
            type Value = $val;

            #[inline]
            fn load_ordered(&self, ordering: Ordering) -> $val {
                self.load(ordering)
            }

            #[inline]
            fn store_ordered(&self, value: $val, ordering: Ordering) {
                self.store(value, ordering);
            }

            #[inline]
            fn cmpxchg_ordered(&self, compare_value: $val, new_value: $val, ordering: Ordering) -> $val {
                let fail_ord = match ordering {
                    Ordering::SeqCst => Ordering::SeqCst,
                    Ordering::Acquire | Ordering::AcqRel => Ordering::Acquire,
                    _ => Ordering::Relaxed,
                };
                match self.compare_exchange(compare_value, new_value, ordering, fail_ord) {
                    Ok(prev) | Err(prev) => prev,
                }
            }

            #[inline]
            fn xchg_ordered(&self, new_value: $val, ordering: Ordering) -> $val {
                self.swap(new_value, ordering)
            }
        }
    };
}

impl_atomic_cell!(AtomicUsize, usize);
impl_atomic_cell!(AtomicU64, u64);
impl_atomic_cell!(AtomicI64, i64);
impl_atomic_cell!(AtomicU32, u32);
impl_atomic_cell!(AtomicI32, i32);

/// Raw access barrier (`RawAccessBarrier<decorators>` in HotSpot 25).
pub struct RawAccessBarrier<const DECORATORS: DecoratorSet>;

impl<const DECORATORS: DecoratorSet> RawAccessBarrier<DECORATORS> {
    #[inline]
    pub fn load<C: AtomicCell>(cell: &C) -> C::Value {
        cell.load_ordered(load_ordering(DECORATORS))
    }

    #[inline]
    pub fn store<C: AtomicCell>(cell: &C, value: C::Value) {
        cell.store_ordered(value, store_ordering(DECORATORS));
    }

    #[inline]
    pub fn atomic_cmpxchg<C: AtomicCell>(
        cell: &C,
        compare_value: C::Value,
        new_value: C::Value,
    ) -> C::Value {
        cell.cmpxchg_ordered(compare_value, new_value, rmw_ordering(DECORATORS))
    }

    #[inline]
    pub fn atomic_xchg<C: AtomicCell>(cell: &C, new_value: C::Value) -> C::Value {
        cell.xchg_ordered(new_value, rmw_ordering(DECORATORS))
    }

    /// Computes a field pointer at `byte_offset` from `base` (`AccessInternal::field_addr`).
    ///
    /// # Safety
    /// Caller must ensure `base` + `byte_offset` is within the same allocated object.
    #[inline]
    pub unsafe fn field_addr(base: *mut u8, byte_offset: isize) -> *mut u8 {
        unsafe { base.offset(byte_offset) }
    }

    /// Raw pointer load honoring `MO_VOLATILE`/`MO_RELAXED`/`MO_ACQUIRE`/`MO_SEQ_CST`.
    ///
    /// # Safety
    /// `addr` must be valid, properly aligned for `T`, and readable.
    #[inline]
    pub unsafe fn load_ptr<T: Copy>(addr: *const T) -> T {
        unsafe {
            if has_decorator(DECORATORS, MO_SEQ_CST) {
                std::sync::atomic::fence(Ordering::SeqCst);
                let v = std::ptr::read_volatile(addr);
                std::sync::atomic::fence(Ordering::SeqCst);
                v
            } else if has_decorator(DECORATORS, MO_ACQUIRE) {
                let v = std::ptr::read_volatile(addr);
                std::sync::atomic::fence(Ordering::Acquire);
                v
            } else if has_decorator(DECORATORS, MO_RELAXED) {
                std::ptr::read_volatile(addr)
            } else {
                std::ptr::read(addr)
            }
        }
    }

    /// Raw pointer store honoring `MO_VOLATILE`/`MO_RELAXED`/`MO_RELEASE`/`MO_SEQ_CST`.
    ///
    /// # Safety
    /// `addr` must be valid, properly aligned for `T`, and writable.
    #[inline]
    pub unsafe fn store_ptr<T: Copy>(addr: *mut T, value: T) {
        unsafe {
            if has_decorator(DECORATORS, MO_SEQ_CST) {
                std::sync::atomic::fence(Ordering::SeqCst);
                std::ptr::write_volatile(addr, value);
                std::sync::atomic::fence(Ordering::SeqCst);
            } else if has_decorator(DECORATORS, MO_RELEASE) {
                std::sync::atomic::fence(Ordering::Release);
                std::ptr::write_volatile(addr, value);
            } else if has_decorator(DECORATORS, MO_RELAXED) {
                std::ptr::write_volatile(addr, value);
            } else {
                std::ptr::write(addr, value);
            }
        }
    }
}

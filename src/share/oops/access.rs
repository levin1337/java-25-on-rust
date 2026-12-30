/*
 * Port of OpenJDK 25 HotSpot Access API (share/oops/access.hpp, access.inline.hpp)
 *
 * Declarative memory-access facade (`Access`, `RawAccess`, `HeapAccess`,
 * `NativeAccess`, `ArrayAccess`) parametrized by `DecoratorSet` bitflags.
 */

use super::accessBackend::{AtomicCell, RawAccessBarrier};
use super::accessDecorators::{
    AS_RAW, DECORATORS_NONE, DecoratorSet, IN_HEAP, IN_NATIVE, IS_ARRAY,
    verify_decorator_consistency,
};

/// Main HotSpot Access API entry point (`Access<decorators>`).
pub struct Access<const DECORATORS: DecoratorSet = DECORATORS_NONE>;

impl<const DECORATORS: DecoratorSet> Access<DECORATORS> {
    #[inline]
    pub fn load<C: AtomicCell>(cell: &C) -> C::Value {
        debug_assert!(verify_decorator_consistency(DECORATORS));
        RawAccessBarrier::<DECORATORS>::load(cell)
    }

    #[inline]
    pub fn store<C: AtomicCell>(cell: &C, value: C::Value) {
        debug_assert!(verify_decorator_consistency(DECORATORS));
        RawAccessBarrier::<DECORATORS>::store(cell, value);
    }

    #[inline]
    pub fn atomic_cmpxchg<C: AtomicCell>(
        cell: &C,
        compare_value: C::Value,
        new_value: C::Value,
    ) -> C::Value {
        debug_assert!(verify_decorator_consistency(DECORATORS));
        RawAccessBarrier::<DECORATORS>::atomic_cmpxchg(cell, compare_value, new_value)
    }

    #[inline]
    pub fn atomic_xchg<C: AtomicCell>(cell: &C, new_value: C::Value) -> C::Value {
        debug_assert!(verify_decorator_consistency(DECORATORS));
        RawAccessBarrier::<DECORATORS>::atomic_xchg(cell, new_value)
    }

    /// Raw pointer load at `addr`.
    ///
    /// # Safety
    /// `addr` must be valid, aligned, and readable.
    #[inline]
    pub unsafe fn load_ptr<T: Copy>(addr: *const T) -> T {
        debug_assert!(verify_decorator_consistency(DECORATORS));
        unsafe { RawAccessBarrier::<DECORATORS>::load_ptr(addr) }
    }

    /// Raw pointer store at `addr`.
    ///
    /// # Safety
    /// `addr` must be valid, aligned, and writable.
    #[inline]
    pub unsafe fn store_ptr<T: Copy>(addr: *mut T, value: T) {
        debug_assert!(verify_decorator_consistency(DECORATORS));
        unsafe { RawAccessBarrier::<DECORATORS>::store_ptr(addr, value) }
    }

    /// Loads a value at `byte_offset` from `base`.
    ///
    /// # Safety
    /// `base + byte_offset` must point to a valid, aligned `T`.
    #[inline]
    pub unsafe fn load_at<T: Copy>(base: *mut u8, byte_offset: isize) -> T {
        debug_assert!(verify_decorator_consistency(DECORATORS));
        unsafe {
            let ptr = RawAccessBarrier::<DECORATORS>::field_addr(base, byte_offset) as *const T;
            RawAccessBarrier::<DECORATORS>::load_ptr(ptr)
        }
    }

    /// Stores `value` at `byte_offset` from `base`.
    ///
    /// # Safety
    /// `base + byte_offset` must point to a valid, aligned, writable `T`.
    #[inline]
    pub unsafe fn store_at<T: Copy>(base: *mut u8, byte_offset: isize, value: T) {
        debug_assert!(verify_decorator_consistency(DECORATORS));
        unsafe {
            let ptr = RawAccessBarrier::<DECORATORS>::field_addr(base, byte_offset) as *mut T;
            RawAccessBarrier::<DECORATORS>::store_ptr(ptr, value);
        }
    }

    /// Copies `count` elements from `src` to `dst` (handles overlapping ranges).
    #[inline]
    pub fn arraycopy<T: Copy>(src: &[T], dst: &mut [T]) {
        debug_assert!(verify_decorator_consistency(DECORATORS));
        let len = src.len().min(dst.len());
        dst[..len].copy_from_slice(&src[..len]);
    }
}

/// Raw access helper (`RawAccess<decorators>` = `AS_RAW | decorators`).
pub struct RawAccess<const DECORATORS: DecoratorSet = DECORATORS_NONE>;

impl<const DECORATORS: DecoratorSet> RawAccess<DECORATORS> {
    pub const FULL_DECORATORS: DecoratorSet = AS_RAW | DECORATORS;

    #[inline]
    pub fn load<C: AtomicCell>(cell: &C) -> C::Value {
        debug_assert!(verify_decorator_consistency(Self::FULL_DECORATORS));
        Access::<DECORATORS>::load(cell)
    }

    #[inline]
    pub fn store<C: AtomicCell>(cell: &C, value: C::Value) {
        debug_assert!(verify_decorator_consistency(Self::FULL_DECORATORS));
        Access::<DECORATORS>::store(cell, value);
    }

    #[inline]
    pub fn atomic_cmpxchg<C: AtomicCell>(
        cell: &C,
        compare_value: C::Value,
        new_value: C::Value,
    ) -> C::Value {
        debug_assert!(verify_decorator_consistency(Self::FULL_DECORATORS));
        Access::<DECORATORS>::atomic_cmpxchg(cell, compare_value, new_value)
    }

    #[inline]
    pub fn atomic_xchg<C: AtomicCell>(cell: &C, new_value: C::Value) -> C::Value {
        debug_assert!(verify_decorator_consistency(Self::FULL_DECORATORS));
        Access::<DECORATORS>::atomic_xchg(cell, new_value)
    }
}

/// Heap access helper (`HeapAccess<decorators>` = `IN_HEAP | decorators`).
pub struct HeapAccess<const DECORATORS: DecoratorSet = DECORATORS_NONE>;

impl<const DECORATORS: DecoratorSet> HeapAccess<DECORATORS> {
    pub const FULL_DECORATORS: DecoratorSet = IN_HEAP | DECORATORS;

    #[inline]
    pub fn load<C: AtomicCell>(cell: &C) -> C::Value {
        debug_assert!(verify_decorator_consistency(Self::FULL_DECORATORS));
        Access::<DECORATORS>::load(cell)
    }

    #[inline]
    pub fn store<C: AtomicCell>(cell: &C, value: C::Value) {
        debug_assert!(verify_decorator_consistency(Self::FULL_DECORATORS));
        Access::<DECORATORS>::store(cell, value);
    }

    #[inline]
    pub fn atomic_cmpxchg<C: AtomicCell>(
        cell: &C,
        compare_value: C::Value,
        new_value: C::Value,
    ) -> C::Value {
        debug_assert!(verify_decorator_consistency(Self::FULL_DECORATORS));
        Access::<DECORATORS>::atomic_cmpxchg(cell, compare_value, new_value)
    }

    #[inline]
    pub fn atomic_xchg<C: AtomicCell>(cell: &C, new_value: C::Value) -> C::Value {
        debug_assert!(verify_decorator_consistency(Self::FULL_DECORATORS));
        Access::<DECORATORS>::atomic_xchg(cell, new_value)
    }
}

/// Native / off-heap root access helper (`NativeAccess<decorators>` = `IN_NATIVE | decorators`).
pub struct NativeAccess<const DECORATORS: DecoratorSet = DECORATORS_NONE>;

impl<const DECORATORS: DecoratorSet> NativeAccess<DECORATORS> {
    pub const FULL_DECORATORS: DecoratorSet = IN_NATIVE | DECORATORS;

    #[inline]
    pub fn load<C: AtomicCell>(cell: &C) -> C::Value {
        debug_assert!(verify_decorator_consistency(Self::FULL_DECORATORS));
        Access::<DECORATORS>::load(cell)
    }

    #[inline]
    pub fn store<C: AtomicCell>(cell: &C, value: C::Value) {
        debug_assert!(verify_decorator_consistency(Self::FULL_DECORATORS));
        Access::<DECORATORS>::store(cell, value);
    }

    #[inline]
    pub fn atomic_cmpxchg<C: AtomicCell>(
        cell: &C,
        compare_value: C::Value,
        new_value: C::Value,
    ) -> C::Value {
        debug_assert!(verify_decorator_consistency(Self::FULL_DECORATORS));
        Access::<DECORATORS>::atomic_cmpxchg(cell, compare_value, new_value)
    }

    #[inline]
    pub fn atomic_xchg<C: AtomicCell>(cell: &C, new_value: C::Value) -> C::Value {
        debug_assert!(verify_decorator_consistency(Self::FULL_DECORATORS));
        Access::<DECORATORS>::atomic_xchg(cell, new_value)
    }
}

/// Heap array access helper (`ArrayAccess<decorators>` = `IN_HEAP | IS_ARRAY | decorators`).
pub struct ArrayAccess<const DECORATORS: DecoratorSet = DECORATORS_NONE>;

impl<const DECORATORS: DecoratorSet> ArrayAccess<DECORATORS> {
    pub const FULL_DECORATORS: DecoratorSet = IN_HEAP | IS_ARRAY | DECORATORS;

    #[inline]
    pub fn arraycopy<T: Copy>(src: &[T], dst: &mut [T]) {
        debug_assert!(verify_decorator_consistency(Self::FULL_DECORATORS));
        Access::<DECORATORS>::arraycopy(src, dst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::share::oops::accessDecorators::{
        MO_ACQUIRE, MO_RELEASE, MO_SEQ_CST, MO_UNORDERED, ON_STRONG_OOP_REF, ON_WEAK_OOP_REF,
        decorator_fixup, has_decorator,
    };
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn access_atomic_load_store_cas_xchg() {
        let cell = AtomicUsize::new(10);
        assert_eq!(HeapAccess::<MO_ACQUIRE>::load(&cell), 10);
        HeapAccess::<MO_RELEASE>::store(&cell, 20);
        assert_eq!(RawAccess::<MO_SEQ_CST>::load(&cell), 20);

        let prev = HeapAccess::<MO_SEQ_CST>::atomic_cmpxchg(&cell, 20, 30);
        assert_eq!(prev, 20);
        assert_eq!(NativeAccess::<MO_ACQUIRE>::load(&cell), 30);

        let old = NativeAccess::<MO_SEQ_CST>::atomic_xchg(&cell, 99);
        assert_eq!(old, 30);
        assert_eq!(cell.load(std::sync::atomic::Ordering::SeqCst), 99);
    }

    #[test]
    fn decorator_fixup_and_consistency() {
        let d = decorator_fixup(IN_HEAP, true);
        assert!(has_decorator(d, ON_STRONG_OOP_REF));
        assert!(has_decorator(d, MO_UNORDERED));
        assert!(verify_decorator_consistency(d));
        assert!(!verify_decorator_consistency(
            ON_STRONG_OOP_REF | ON_WEAK_OOP_REF
        ));
    }
}

//! Port of OpenJDK 25 HotSpot `os_cpu/windows_x86/atomic_windows_x86.hpp`.
//!
//! Real x86_64 atomic operations backed by `std::sync::atomic` (lowering to
//! `LOCK XADD`, `XCHG`, `LOCK CMPXCHG`, and TSO volatile loads/stores on x86_64).

use std::sync::atomic::{
    AtomicI8, AtomicI16, AtomicI32, AtomicI64, AtomicIsize, AtomicPtr, AtomicU8, AtomicU16,
    AtomicU32, AtomicU64, AtomicUsize, Ordering,
};

use super::orderAccess_windows_x86::OrderAccess;

/// Mirrors HotSpot `atomic_memory_order` (`runtime/atomic.hpp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtomicMemoryOrder {
    Relaxed,
    Acquire,
    Release,
    AcqRel,
    Conservative,
}

impl AtomicMemoryOrder {
    #[inline]
    pub const fn to_ordering(self) -> Ordering {
        match self {
            Self::Relaxed => Ordering::Relaxed,
            Self::Acquire => Ordering::Acquire,
            Self::Release => Ordering::Release,
            Self::AcqRel => Ordering::AcqRel,
            Self::Conservative => Ordering::SeqCst,
        }
    }

    #[inline]
    pub const fn to_load_ordering(self) -> Ordering {
        match self {
            Self::Relaxed => Ordering::Relaxed,
            Self::Acquire | Self::Release | Self::AcqRel => Ordering::Acquire,
            Self::Conservative => Ordering::SeqCst,
        }
    }

    #[inline]
    pub const fn to_store_ordering(self) -> Ordering {
        match self {
            Self::Relaxed => Ordering::Relaxed,
            Self::Acquire | Self::Release | Self::AcqRel => Ordering::Release,
            Self::Conservative => Ordering::SeqCst,
        }
    }
}

/// Mirrors HotSpot `ScopedFenceType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopedFenceType {
    XAcquire,
    ReleaseX,
    ReleaseXFence,
}

/// Mirrors `ScopedFence<T>` specializations in `atomic_windows_x86.hpp`.
pub struct ScopedFence;

impl ScopedFence {
    #[inline]
    pub fn prefix(kind: ScopedFenceType) {
        match kind {
            ScopedFenceType::XAcquire => {}
            ScopedFenceType::ReleaseX => OrderAccess::release(),
            ScopedFenceType::ReleaseXFence => OrderAccess::release(),
        }
    }

    #[inline]
    pub fn postfix(kind: ScopedFenceType) {
        match kind {
            ScopedFenceType::XAcquire => OrderAccess::acquire(),
            ScopedFenceType::ReleaseX => {}
            ScopedFenceType::ReleaseXFence => OrderAccess::fence(),
        }
    }
}

/// Port of HotSpot `Atomic` platform operations for Windows x86_64.
pub struct Atomic;

impl Atomic {
    // -----------------------------------------------------------------------
    // Load / Load-Acquire
    // -----------------------------------------------------------------------

    #[inline]
    pub unsafe fn load_i8(ptr: *const i8) -> i8 {
        unsafe { (*(ptr as *const AtomicI8)).load(Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn load_u8(ptr: *const u8) -> u8 {
        unsafe { (*(ptr as *const AtomicU8)).load(Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn load_i16(ptr: *const i16) -> i16 {
        unsafe { (*(ptr as *const AtomicI16)).load(Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn load_u16(ptr: *const u16) -> u16 {
        unsafe { (*(ptr as *const AtomicU16)).load(Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn load_i32(ptr: *const i32) -> i32 {
        unsafe { (*(ptr as *const AtomicI32)).load(Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn load_u32(ptr: *const u32) -> u32 {
        unsafe { (*(ptr as *const AtomicU32)).load(Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn load_i64(ptr: *const i64) -> i64 {
        unsafe { (*(ptr as *const AtomicI64)).load(Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn load_u64(ptr: *const u64) -> u64 {
        unsafe { (*(ptr as *const AtomicU64)).load(Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn load_usize(ptr: *const usize) -> usize {
        unsafe { (*(ptr as *const AtomicUsize)).load(Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn load_isize(ptr: *const isize) -> isize {
        unsafe { (*(ptr as *const AtomicIsize)).load(Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn load_ptr<T>(ptr: *const *mut T) -> *mut T {
        unsafe { (*(ptr as *const AtomicPtr<T>)).load(Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn load_acquire_i32(ptr: *const i32) -> i32 {
        unsafe { (*(ptr as *const AtomicI32)).load(Ordering::Acquire) }
    }

    #[inline]
    pub unsafe fn load_acquire_i64(ptr: *const i64) -> i64 {
        unsafe { (*(ptr as *const AtomicI64)).load(Ordering::Acquire) }
    }

    #[inline]
    pub unsafe fn load_acquire_usize(ptr: *const usize) -> usize {
        unsafe { (*(ptr as *const AtomicUsize)).load(Ordering::Acquire) }
    }

    #[inline]
    pub unsafe fn load_acquire_ptr<T>(ptr: *const *mut T) -> *mut T {
        unsafe { (*(ptr as *const AtomicPtr<T>)).load(Ordering::Acquire) }
    }

    // -----------------------------------------------------------------------
    // Store / Release-Store / Release-Store-Fence
    // -----------------------------------------------------------------------

    #[inline]
    pub unsafe fn store_i8(ptr: *mut i8, val: i8) {
        unsafe { (*(ptr as *const AtomicI8)).store(val, Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn store_u8(ptr: *mut u8, val: u8) {
        unsafe { (*(ptr as *const AtomicU8)).store(val, Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn store_i16(ptr: *mut i16, val: i16) {
        unsafe { (*(ptr as *const AtomicI16)).store(val, Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn store_u16(ptr: *mut u16, val: u16) {
        unsafe { (*(ptr as *const AtomicU16)).store(val, Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn store_i32(ptr: *mut i32, val: i32) {
        unsafe { (*(ptr as *const AtomicI32)).store(val, Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn store_u32(ptr: *mut u32, val: u32) {
        unsafe { (*(ptr as *const AtomicU32)).store(val, Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn store_i64(ptr: *mut i64, val: i64) {
        unsafe { (*(ptr as *const AtomicI64)).store(val, Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn store_u64(ptr: *mut u64, val: u64) {
        unsafe { (*(ptr as *const AtomicU64)).store(val, Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn store_usize(ptr: *mut usize, val: usize) {
        unsafe { (*(ptr as *const AtomicUsize)).store(val, Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn store_isize(ptr: *mut isize, val: isize) {
        unsafe { (*(ptr as *const AtomicIsize)).store(val, Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn store_ptr<T>(ptr: *mut *mut T, val: *mut T) {
        unsafe { (*(ptr as *const AtomicPtr<T>)).store(val, Ordering::Relaxed) }
    }

    #[inline]
    pub unsafe fn release_store_i32(ptr: *mut i32, val: i32) {
        unsafe { (*(ptr as *const AtomicI32)).store(val, Ordering::Release) }
    }

    #[inline]
    pub unsafe fn release_store_i64(ptr: *mut i64, val: i64) {
        unsafe { (*(ptr as *const AtomicI64)).store(val, Ordering::Release) }
    }

    #[inline]
    pub unsafe fn release_store_usize(ptr: *mut usize, val: usize) {
        unsafe { (*(ptr as *const AtomicUsize)).store(val, Ordering::Release) }
    }

    #[inline]
    pub unsafe fn release_store_ptr<T>(ptr: *mut *mut T, val: *mut T) {
        unsafe { (*(ptr as *const AtomicPtr<T>)).store(val, Ordering::Release) }
    }

    #[inline]
    pub unsafe fn release_store_fence_i32(ptr: *mut i32, val: i32) {
        unsafe { (*(ptr as *const AtomicI32)).store(val, Ordering::SeqCst) }
    }

    #[inline]
    pub unsafe fn release_store_fence_i64(ptr: *mut i64, val: i64) {
        unsafe { (*(ptr as *const AtomicI64)).store(val, Ordering::SeqCst) }
    }

    #[inline]
    pub unsafe fn release_store_fence_usize(ptr: *mut usize, val: usize) {
        unsafe { (*(ptr as *const AtomicUsize)).store(val, Ordering::SeqCst) }
    }

    // -----------------------------------------------------------------------
    // PlatformAdd (InterlockedAdd / InterlockedAdd64)
    // -----------------------------------------------------------------------

    /// Mirrors `Atomic::PlatformAdd<4>::add_then_fetch`.
    #[inline]
    pub unsafe fn add_then_fetch_i32(
        dest: *mut i32,
        add_value: i32,
        order: AtomicMemoryOrder,
    ) -> i32 {
        let prev = unsafe { (*(dest as *const AtomicI32)).fetch_add(add_value, order.to_ordering()) };
        prev.wrapping_add(add_value)
    }

    /// Mirrors `Atomic::PlatformAdd<4>::fetch_then_add`.
    #[inline]
    pub unsafe fn fetch_then_add_i32(
        dest: *mut i32,
        add_value: i32,
        order: AtomicMemoryOrder,
    ) -> i32 {
        unsafe { (*(dest as *const AtomicI32)).fetch_add(add_value, order.to_ordering()) }
    }

    /// Mirrors `Atomic::PlatformAdd<8>::add_then_fetch`.
    #[inline]
    pub unsafe fn add_then_fetch_i64(
        dest: *mut i64,
        add_value: i64,
        order: AtomicMemoryOrder,
    ) -> i64 {
        let prev = unsafe { (*(dest as *const AtomicI64)).fetch_add(add_value, order.to_ordering()) };
        prev.wrapping_add(add_value)
    }

    /// Mirrors `Atomic::PlatformAdd<8>::fetch_then_add`.
    #[inline]
    pub unsafe fn fetch_then_add_i64(
        dest: *mut i64,
        add_value: i64,
        order: AtomicMemoryOrder,
    ) -> i64 {
        unsafe { (*(dest as *const AtomicI64)).fetch_add(add_value, order.to_ordering()) }
    }

    #[inline]
    pub unsafe fn add_then_fetch_usize(
        dest: *mut usize,
        add_value: usize,
        order: AtomicMemoryOrder,
    ) -> usize {
        let prev =
            unsafe { (*(dest as *const AtomicUsize)).fetch_add(add_value, order.to_ordering()) };
        prev.wrapping_add(add_value)
    }

    #[inline]
    pub unsafe fn fetch_then_add_usize(
        dest: *mut usize,
        add_value: usize,
        order: AtomicMemoryOrder,
    ) -> usize {
        unsafe { (*(dest as *const AtomicUsize)).fetch_add(add_value, order.to_ordering()) }
    }

    // -----------------------------------------------------------------------
    // PlatformXchg (InterlockedExchange / InterlockedExchange64)
    // -----------------------------------------------------------------------

    #[inline]
    pub unsafe fn xchg_i32(
        dest: *mut i32,
        exchange_value: i32,
        order: AtomicMemoryOrder,
    ) -> i32 {
        unsafe { (*(dest as *const AtomicI32)).swap(exchange_value, order.to_ordering()) }
    }

    #[inline]
    pub unsafe fn xchg_i64(
        dest: *mut i64,
        exchange_value: i64,
        order: AtomicMemoryOrder,
    ) -> i64 {
        unsafe { (*(dest as *const AtomicI64)).swap(exchange_value, order.to_ordering()) }
    }

    #[inline]
    pub unsafe fn xchg_usize(
        dest: *mut usize,
        exchange_value: usize,
        order: AtomicMemoryOrder,
    ) -> usize {
        unsafe { (*(dest as *const AtomicUsize)).swap(exchange_value, order.to_ordering()) }
    }

    #[inline]
    pub unsafe fn xchg_ptr<T>(
        dest: *mut *mut T,
        exchange_value: *mut T,
        order: AtomicMemoryOrder,
    ) -> *mut T {
        unsafe { (*(dest as *const AtomicPtr<T>)).swap(exchange_value, order.to_ordering()) }
    }

    // -----------------------------------------------------------------------
    // PlatformCmpxchg (_InterlockedCompareExchange8 / 32 / 64)
    // Returns the previous value at `dest` (HotSpot semantics).
    // -----------------------------------------------------------------------

    #[inline]
    pub unsafe fn cmpxchg_i8(
        dest: *mut i8,
        compare_value: i8,
        exchange_value: i8,
        order: AtomicMemoryOrder,
    ) -> i8 {
        let ord = order.to_ordering();
        let fail_ord = order.to_load_ordering();
        match unsafe {
            (*(dest as *const AtomicI8)).compare_exchange(
                compare_value,
                exchange_value,
                ord,
                fail_ord,
            )
        } {
            Ok(prev) | Err(prev) => prev,
        }
    }

    #[inline]
    pub unsafe fn cmpxchg_u8(
        dest: *mut u8,
        compare_value: u8,
        exchange_value: u8,
        order: AtomicMemoryOrder,
    ) -> u8 {
        let ord = order.to_ordering();
        let fail_ord = order.to_load_ordering();
        match unsafe {
            (*(dest as *const AtomicU8)).compare_exchange(
                compare_value,
                exchange_value,
                ord,
                fail_ord,
            )
        } {
            Ok(prev) | Err(prev) => prev,
        }
    }

    #[inline]
    pub unsafe fn cmpxchg_i32(
        dest: *mut i32,
        compare_value: i32,
        exchange_value: i32,
        order: AtomicMemoryOrder,
    ) -> i32 {
        let ord = order.to_ordering();
        let fail_ord = order.to_load_ordering();
        match unsafe {
            (*(dest as *const AtomicI32)).compare_exchange(
                compare_value,
                exchange_value,
                ord,
                fail_ord,
            )
        } {
            Ok(prev) | Err(prev) => prev,
        }
    }

    #[inline]
    pub unsafe fn cmpxchg_i64(
        dest: *mut i64,
        compare_value: i64,
        exchange_value: i64,
        order: AtomicMemoryOrder,
    ) -> i64 {
        let ord = order.to_ordering();
        let fail_ord = order.to_load_ordering();
        match unsafe {
            (*(dest as *const AtomicI64)).compare_exchange(
                compare_value,
                exchange_value,
                ord,
                fail_ord,
            )
        } {
            Ok(prev) | Err(prev) => prev,
        }
    }

    #[inline]
    pub unsafe fn cmpxchg_usize(
        dest: *mut usize,
        compare_value: usize,
        exchange_value: usize,
        order: AtomicMemoryOrder,
    ) -> usize {
        let ord = order.to_ordering();
        let fail_ord = order.to_load_ordering();
        match unsafe {
            (*(dest as *const AtomicUsize)).compare_exchange(
                compare_value,
                exchange_value,
                ord,
                fail_ord,
            )
        } {
            Ok(prev) | Err(prev) => prev,
        }
    }

    #[inline]
    pub unsafe fn cmpxchg_ptr<T>(
        dest: *mut *mut T,
        compare_value: *mut T,
        exchange_value: *mut T,
        order: AtomicMemoryOrder,
    ) -> *mut T {
        let ord = order.to_ordering();
        let fail_ord = order.to_load_ordering();
        match unsafe {
            (*(dest as *const AtomicPtr<T>)).compare_exchange(
                compare_value,
                exchange_value,
                ord,
                fail_ord,
            )
        } {
            Ok(prev) | Err(prev) => prev,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_atomic_add_xchg_cmpxchg_32_64() {
        let mut v32: i32 = 10;
        let mut v64: i64 = 100;
        let mut v8: i8 = 1;

        unsafe {
            assert_eq!(
                Atomic::add_then_fetch_i32(&mut v32, 5, AtomicMemoryOrder::Conservative),
                15
            );
            assert_eq!(
                Atomic::fetch_then_add_i32(&mut v32, 7, AtomicMemoryOrder::AcqRel),
                15
            );
            assert_eq!(Atomic::load_i32(&v32), 22);

            let old = Atomic::xchg_i32(&mut v32, 99, AtomicMemoryOrder::Conservative);
            assert_eq!(old, 22);
            assert_eq!(Atomic::load_acquire_i32(&v32), 99);

            // Successful CAS
            assert_eq!(
                Atomic::cmpxchg_i32(&mut v32, 99, 123, AtomicMemoryOrder::Conservative),
                99
            );
            // Failed CAS returns current value
            assert_eq!(
                Atomic::cmpxchg_i32(&mut v32, 99, 456, AtomicMemoryOrder::Conservative),
                123
            );

            // 64-bit
            assert_eq!(
                Atomic::add_then_fetch_i64(&mut v64, -25, AtomicMemoryOrder::Conservative),
                75
            );
            assert_eq!(
                Atomic::xchg_i64(&mut v64, 500, AtomicMemoryOrder::Conservative),
                75
            );
            assert_eq!(
                Atomic::cmpxchg_i64(&mut v64, 500, 1000, AtomicMemoryOrder::Conservative),
                500
            );
            assert_eq!(Atomic::load_i64(&v64), 1000);

            // 8-bit CAS
            assert_eq!(
                Atomic::cmpxchg_i8(&mut v8, 1, 2, AtomicMemoryOrder::Conservative),
                1
            );
            assert_eq!(Atomic::load_i8(&v8), 2);
        }
    }
}

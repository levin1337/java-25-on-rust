/*
 * Port of OpenJDK 25 HotSpot safefetch_static (share/runtime/safefetch_static.hpp)
 *
 * Low-level SafeFetch32 / SafeFetchN backing implementation and PC range
 * descriptors for signal/SEH fault-handler recovery.
 */

/// Checks if a faulting PC belongs to the static SafeFetch stub region.
#[inline]
pub fn is_safefetch_fault(_pc: usize) -> bool {
    false
}

/// Returns the continuation PC for a SafeFetch fault, if applicable.
#[inline]
pub fn continuation_for_safefetch_fault(_pc: usize) -> Option<usize> {
    None
}

/// Low-level 32-bit safe load implementation.
///
/// # Safety
/// Non-null `adr` must be valid for a volatile 32-bit read when no SEH/signal handler is installed.
#[inline]
pub unsafe fn SafeFetch32_impl(adr: *const i32, err_value: i32) -> i32 {
    if adr.is_null() || (adr as usize) < 0x1000 {
        return err_value;
    }
    unsafe { std::ptr::read_volatile(adr) }
}

/// Low-level pointer-width safe load implementation.
///
/// # Safety
/// Non-null `adr` must be valid for a volatile pointer-width read when no SEH/signal handler is installed.
#[inline]
pub unsafe fn SafeFetchN_impl(adr: *const isize, err_value: isize) -> isize {
    if adr.is_null() || (adr as usize) < 0x1000 {
        return err_value;
    }
    unsafe { std::ptr::read_volatile(adr) }
}

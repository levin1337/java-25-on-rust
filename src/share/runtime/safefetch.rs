/*
 * Port of OpenJDK 25 HotSpot SafeFetch (share/runtime/safefetch.hpp)
 *
 * Allows loading a 32-bit or pointer-sized value from an address that may be
 * invalid (e.g., null or unmapped), returning `err_value` on fault or null.
 */

use super::safefetch_static;

/// Safely loads an `i32` from `adr`, returning `err_value` if `adr` is null or unreadable.
///
/// # Safety
/// If `adr` is non-null, it must be aligned and point to readable memory on platforms
/// without OS fault-handler interception active.
#[inline]
pub unsafe fn SafeFetch32(adr: *const i32, err_value: i32) -> i32 {
    unsafe { safefetch_static::SafeFetch32_impl(adr, err_value) }
}

/// Safely loads an `isize` from `adr`, returning `err_value` if `adr` is null or unreadable.
///
/// # Safety
/// If `adr` is non-null, it must be aligned and point to readable memory on platforms
/// without OS fault-handler interception active.
#[inline]
pub unsafe fn SafeFetchN(adr: *const isize, err_value: isize) -> isize {
    unsafe { safefetch_static::SafeFetchN_impl(adr, err_value) }
}

/// Convenience check returning whether `adr` is readable via `SafeFetchN`.
///
/// # Safety
/// Caller must ensure `adr` is safe to probe under active SafeFetch handling.
#[inline]
pub unsafe fn is_readable_pointer(adr: *const u8) -> bool {
    if adr.is_null() {
        return false;
    }
    let sentinel1: isize = 0x1337_cafe_usize as isize;
    let sentinel2: isize = 0xdead_beef_usize as isize;
    let ptr = adr as *const isize;
    unsafe { SafeFetchN(ptr, sentinel1) != sentinel1 || SafeFetchN(ptr, sentinel2) != sentinel2 }
}

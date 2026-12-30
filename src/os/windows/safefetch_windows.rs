//! Port of OpenJDK 25 HotSpot `os/windows/safefetch_windows.hpp` and
//! `safefetch_static_windows.cpp`.
//!
//! Safe memory reads (`SafeFetch32`, `SafeFetchN`) that return `err_value`
//! instead of crashing when `adr` points to unmapped, null, or `PAGE_NOACCESS`
//! memory, implemented via Win32 `ReadProcessMemory(GetCurrentProcess(), ...)`.

use std::ffi::c_void;

use crate::os_cpu::windows_x86::os_windows_x86::ContextX64;

pub type Handle = *mut c_void;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> Handle;
    fn ReadProcessMemory(
        h_process: Handle,
        lp_base_address: *const c_void,
        lp_buffer: *mut c_void,
        n_size: usize,
        lp_number_of_bytes_read: *mut usize,
    ) -> i32;
}

/// Safe fetch of any `Copy` value at `adr`; returns `err_value` on access fault.
#[inline]
pub fn safe_fetch_xx<T: Copy>(adr: *const T, err_value: T) -> T {
    if adr.is_null() {
        return err_value;
    }
    let mut val = err_value;
    let mut bytes_read: usize = 0;
    let ok = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            adr as *const c_void,
            (&mut val as *mut T) as *mut c_void,
            std::mem::size_of::<T>(),
            &mut bytes_read,
        )
    };
    if ok != 0 && bytes_read == std::mem::size_of::<T>() {
        val
    } else {
        err_value
    }
}

/// Mirrors `SafeFetch32_impl(const int* adr, int errValue)`.
#[inline]
pub fn safe_fetch32_impl(adr: *const i32, err_value: i32) -> i32 {
    safe_fetch_xx(adr, err_value)
}

/// Mirrors `SafeFetchN_impl(const intptr_t* adr, intptr_t errValue)`.
#[inline]
pub fn safe_fetch_n_impl(adr: *const isize, err_value: isize) -> isize {
    safe_fetch_xx(adr, err_value)
}

/// Public HotSpot-named entry points.
#[inline]
pub fn SafeFetch32(adr: *const i32, err_value: i32) -> i32 {
    safe_fetch32_impl(adr, err_value)
}

#[inline]
pub fn SafeFetchN(adr: *const isize, err_value: isize) -> isize {
    safe_fetch_n_impl(adr, err_value)
}

/// Returns true if `adr` is readable (1 byte probe via SafeFetch).
#[inline]
pub fn is_readable_pointer(adr: *const c_void) -> bool {
    if adr.is_null() {
        return false;
    }
    let mut byte: u8 = 0;
    let mut bytes_read: usize = 0;
    let ok = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            adr,
            (&mut byte as *mut u8) as *mut c_void,
            1,
            &mut bytes_read,
        )
    };
    ok != 0 && bytes_read == 1
}

/// Mirrors `handle_safefetch` (`safefetch_static_windows.cpp`) for static-assembly
/// fault PC redirection.
pub fn handle_safefetch(
    pc: usize,
    fault32_pc: usize,
    cont32_pc: usize,
    faultn_pc: usize,
    contn_pc: usize,
    ctx: &mut ContextX64,
) -> bool {
    if pc == fault32_pc && fault32_pc != 0 {
        ctx.rip = cont32_pc as u64;
        return true;
    }
    if pc == faultn_pc && faultn_pc != 0 {
        ctx.rip = contn_pc as u64;
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safefetch_valid_and_invalid() {
        let v32: i32 = 0x1234_5678;
        let vn: isize = 0x0102_0304_0506_0708;

        assert_eq!(SafeFetch32(&v32, -1), 0x1234_5678);
        assert_eq!(SafeFetchN(&vn, -1), 0x0102_0304_0506_0708);

        // Null and unmapped low-page addresses must return err_value without crashing
        assert_eq!(SafeFetch32(std::ptr::null(), -42), -42);
        assert_eq!(SafeFetchN(std::ptr::null(), -99), -99);
        assert_eq!(SafeFetch32(0x100usize as *const i32, -77), -77);
        assert!(is_readable_pointer(&v32 as *const i32 as *const c_void));
        assert!(!is_readable_pointer(std::ptr::null()));
    }
}

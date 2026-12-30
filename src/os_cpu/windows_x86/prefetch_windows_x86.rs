//! Port of OpenJDK 25 HotSpot `os_cpu/windows_x86/prefetch_windows_x86.inline.hpp`.
//!
//! Hardware cache prefetch hints for x86_64.

use std::ffi::c_void;

pub struct Prefetch;

impl Prefetch {
    /// Prefetch memory at `loc + interval` into L1 cache for reading.
    #[inline]
    pub fn read(loc: *const c_void, interval: isize) {
        #[cfg(target_arch = "x86_64")]
        {
            if !loc.is_null() {
                let addr = (loc as *const i8).wrapping_offset(interval);
                #[allow(unused_unsafe)]
                unsafe {
                    core::arch::x86_64::_mm_prefetch(addr, core::arch::x86_64::_MM_HINT_T0);
                }
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            let _ = (loc, interval);
        }
    }

    /// Prefetch memory at `loc + interval` for writing.
    #[inline]
    pub fn write(loc: *mut c_void, interval: isize) {
        #[cfg(target_arch = "x86_64")]
        {
            if !loc.is_null() {
                let addr = (loc as *const i8).wrapping_offset(interval);
                #[allow(unused_unsafe)]
                unsafe {
                    core::arch::x86_64::_mm_prefetch(addr, core::arch::x86_64::_MM_HINT_T0);
                }
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            let _ = (loc, interval);
        }
    }
}

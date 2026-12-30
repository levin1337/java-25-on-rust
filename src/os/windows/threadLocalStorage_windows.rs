//! Port of OpenJDK 25 HotSpot `os/windows/threadLocalStorage_windows.cpp`.
//!
//! Real Win32 Thread-Local Storage (`TlsAlloc`, `TlsFree`, `TlsGetValue`,
//! `TlsSetValue`) storing the current `Thread*` pointer.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

const TLS_OUT_OF_INDEXES: u32 = 0xFFFF_FFFF;
const ERROR_SUCCESS: u32 = 0;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn TlsAlloc() -> u32;
    fn TlsFree(dw_tls_index: u32) -> i32;
    fn TlsGetValue(dw_tls_index: u32) -> *mut c_void;
    fn TlsSetValue(dw_tls_index: u32, lp_tls_value: *mut c_void) -> i32;
    fn GetLastError() -> u32;
}

static THREAD_KEY: AtomicU32 = AtomicU32::new(TLS_OUT_OF_INDEXES);
static INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Port of HotSpot `ThreadLocalStorage` for Windows.
pub struct ThreadLocalStorage;

impl ThreadLocalStorage {
    /// Mirrors `ThreadLocalStorage::init()`.
    /// Idempotent if already initialized.
    pub fn init() {
        if INITIALIZED.load(Ordering::Acquire) {
            return;
        }
        let key = unsafe { TlsAlloc() };
        assert!(
            key != TLS_OUT_OF_INDEXES,
            "TlsAlloc failed: out of indices (err={})",
            unsafe { GetLastError() }
        );
        if THREAD_KEY
            .compare_exchange(TLS_OUT_OF_INDEXES, key, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            // Another thread raced and initialized first; free our duplicate slot.
            unsafe {
                TlsFree(key);
            }
        }
        INITIALIZED.store(true, Ordering::Release);
    }

    /// Mirrors `ThreadLocalStorage::is_initialized()`.
    #[inline]
    pub fn is_initialized() -> bool {
        INITIALIZED.load(Ordering::Acquire)
    }

    /// Mirrors `ThreadLocalStorage::thread()`.
    #[inline]
    pub fn thread() -> *mut c_void {
        debug_assert!(Self::is_initialized(), "TLS not initialized yet!");
        let key = THREAD_KEY.load(Ordering::Acquire);
        let current = unsafe { TlsGetValue(key) };
        debug_assert!(
            !current.is_null() || unsafe { GetLastError() } == ERROR_SUCCESS,
            "TlsGetValue failed with error code: {}",
            unsafe { GetLastError() }
        );
        current
    }

    /// Mirrors `ThreadLocalStorage::set_thread(Thread* current)`.
    #[inline]
    pub fn set_thread(current: *mut c_void) {
        debug_assert!(Self::is_initialized(), "TLS not initialized yet!");
        let key = THREAD_KEY.load(Ordering::Acquire);
        let res = unsafe { TlsSetValue(key, current) };
        debug_assert!(
            res != 0,
            "TlsSetValue failed with error code: {}",
            unsafe { GetLastError() }
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_tls_per_thread_isolation() {
        ThreadLocalStorage::init();
        assert!(ThreadLocalStorage::is_initialized());

        let main_val = 0xDEAD_BEEFusize as *mut c_void;
        ThreadLocalStorage::set_thread(main_val);
        assert_eq!(ThreadLocalStorage::thread(), main_val);

        let t = thread::spawn(|| {
            // Fresh thread starts with null TLS value
            assert!(ThreadLocalStorage::thread().is_null());
            let worker_val = 0xCAFE_BABEusize as *mut c_void;
            ThreadLocalStorage::set_thread(worker_val);
            assert_eq!(ThreadLocalStorage::thread(), worker_val);
            ThreadLocalStorage::set_thread(std::ptr::null_mut());
        });
        t.join().unwrap();

        // Main thread's TLS value is untouched
        assert_eq!(ThreadLocalStorage::thread(), main_val);
        ThreadLocalStorage::set_thread(std::ptr::null_mut());
    }
}

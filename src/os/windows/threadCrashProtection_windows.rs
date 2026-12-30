//! Port of OpenJDK 25 HotSpot `os/windows/threadCrashProtection_windows.hpp`
//! and `threadCrashProtection_windows.cpp`.
//!
//! Crash protection scope used by JFR sampler threads.

use std::ffi::c_void;
use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicPtr, Ordering};

use super::threadLocalStorage_windows::ThreadLocalStorage;

static PROTECTED_THREAD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static CRASH_PROTECTION: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

/// Callback trait mirroring HotSpot `CrashProtectionCallback`.
pub trait CrashProtectionCallback {
    fn call(&mut self);
}

impl<F: FnMut()> CrashProtectionCallback for F {
    fn call(&mut self) {
        self();
    }
}

/// Port of HotSpot `ThreadCrashProtection` (`threadCrashProtection_windows.hpp`).
pub struct ThreadCrashProtection {
    thread: *mut c_void,
}

impl ThreadCrashProtection {
    /// Mirrors `ThreadCrashProtection::ThreadCrashProtection()`.
    pub fn new() -> Self {
        let thr = if ThreadLocalStorage::is_initialized() {
            ThreadLocalStorage::thread()
        } else {
            std::ptr::null_mut()
        };
        PROTECTED_THREAD.store(thr, Ordering::SeqCst);
        Self { thread: thr }
    }

    /// Creates a crash protection scope for an explicit thread pointer.
    pub fn new_for_thread(thr: *mut c_void) -> Self {
        PROTECTED_THREAD.store(thr, Ordering::SeqCst);
        Self { thread: thr }
    }

    /// Mirrors `ThreadCrashProtection::is_crash_protected(Thread* thr)`.
    #[inline]
    pub fn is_crash_protected(thr: *mut c_void) -> bool {
        !CRASH_PROTECTION.load(Ordering::Acquire).is_null()
            && PROTECTED_THREAD.load(Ordering::Acquire) == thr
    }

    /// Mirrors `ThreadCrashProtection::call(CrashProtectionCallback& cb)`.
    /// Returns `true` if `cb` completed normally, `false` if an exception/panic occurred.
    pub fn call<C: CrashProtectionCallback>(&mut self, cb: &mut C) -> bool {
        PROTECTED_THREAD.store(self.thread, Ordering::SeqCst);
        CRASH_PROTECTION.store(self as *mut Self as *mut c_void, Ordering::SeqCst);

        let result = panic::catch_unwind(AssertUnwindSafe(|| {
            cb.call();
        }));

        CRASH_PROTECTION.store(std::ptr::null_mut(), Ordering::SeqCst);
        PROTECTED_THREAD.store(std::ptr::null_mut(), Ordering::SeqCst);

        result.is_ok()
    }
}

impl Default for ThreadCrashProtection {
    fn default() -> Self {
        Self::new()
    }
}

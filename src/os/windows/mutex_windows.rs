//! Port of OpenJDK 25 HotSpot `os/windows/mutex_windows.hpp` and
//! `PlatformMutex` / `PlatformMonitor` implementations in `os_windows.cpp`
//! and `os_windows.inline.hpp`.
//!
//! Backed by real Win32 `CRITICAL_SECTION` and `CONDITION_VARIABLE` primitives.
//! Heap-boxed in `Box<UnsafeCell<...>>` so the underlying Win32 structs have a
//! stable address even if the Rust wrapper is moved.

use std::cell::UnsafeCell;
use std::ffi::c_void;

const INFINITE: u32 = 0xFFFF_FFFF;
const ERROR_TIMEOUT: u32 = 1460;

/// Win32 `CRITICAL_SECTION` layout on x86_64 (40 bytes).
#[repr(C)]
pub struct CriticalSection {
    debug_info: *mut c_void,
    lock_count: i32,
    recursion_count: i32,
    owning_thread: *mut c_void,
    lock_semaphore: *mut c_void,
    spin_count: usize,
}

impl Default for CriticalSection {
    fn default() -> Self {
        Self {
            debug_info: std::ptr::null_mut(),
            lock_count: 0,
            recursion_count: 0,
            owning_thread: std::ptr::null_mut(),
            lock_semaphore: std::ptr::null_mut(),
            spin_count: 0,
        }
    }
}

/// Win32 `CONDITION_VARIABLE` layout on x86_64 (8 bytes).
#[repr(C)]
#[derive(Default)]
pub struct ConditionVariable {
    ptr: *mut c_void,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn InitializeCriticalSection(lp_critical_section: *mut CriticalSection);
    fn DeleteCriticalSection(lp_critical_section: *mut CriticalSection);
    fn EnterCriticalSection(lp_critical_section: *mut CriticalSection);
    fn LeaveCriticalSection(lp_critical_section: *mut CriticalSection);
    fn TryEnterCriticalSection(lp_critical_section: *mut CriticalSection) -> i32;
    fn InitializeConditionVariable(condition_variable: *mut ConditionVariable);
    fn WakeConditionVariable(condition_variable: *mut ConditionVariable);
    fn WakeAllConditionVariable(condition_variable: *mut ConditionVariable);
    fn SleepConditionVariableCS(
        condition_variable: *mut ConditionVariable,
        critical_section: *mut CriticalSection,
        dw_milliseconds: u32,
    ) -> i32;
    fn GetLastError() -> u32;
}

/// Port of HotSpot `PlatformMutex` (`mutex_windows.hpp`).
pub struct PlatformMutex {
    mutex: Box<UnsafeCell<CriticalSection>>,
}

unsafe impl Send for PlatformMutex {}
unsafe impl Sync for PlatformMutex {}

impl PlatformMutex {
    pub fn new() -> Self {
        let cs = Box::new(UnsafeCell::new(CriticalSection::default()));
        unsafe {
            InitializeCriticalSection(cs.get());
        }
        Self { mutex: cs }
    }

    #[inline]
    pub fn lock(&self) {
        unsafe {
            EnterCriticalSection(self.mutex.get());
        }
    }

    #[inline]
    pub fn unlock(&self) {
        unsafe {
            LeaveCriticalSection(self.mutex.get());
        }
    }

    #[inline]
    pub fn try_lock(&self) -> bool {
        unsafe { TryEnterCriticalSection(self.mutex.get()) != 0 }
    }

    #[inline]
    pub(crate) fn raw_cs(&self) -> *mut CriticalSection {
        self.mutex.get()
    }
}

impl Default for PlatformMutex {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for PlatformMutex {
    fn drop(&mut self) {
        unsafe {
            DeleteCriticalSection(self.mutex.get());
        }
    }
}

/// Port of HotSpot `PlatformMonitor` (`mutex_windows.hpp`).
///
/// Combines a `PlatformMutex` (`CRITICAL_SECTION`) with a Win32 `CONDITION_VARIABLE`.
pub struct PlatformMonitor {
    mutex: PlatformMutex,
    cond: Box<UnsafeCell<ConditionVariable>>,
}

unsafe impl Send for PlatformMonitor {}
unsafe impl Sync for PlatformMonitor {}

impl PlatformMonitor {
    pub fn new() -> Self {
        let cond = Box::new(UnsafeCell::new(ConditionVariable::default()));
        unsafe {
            InitializeConditionVariable(cond.get());
        }
        Self {
            mutex: PlatformMutex::new(),
            cond,
        }
    }

    #[inline]
    pub fn lock(&self) {
        self.mutex.lock();
    }

    #[inline]
    pub fn unlock(&self) {
        self.mutex.unlock();
    }

    #[inline]
    pub fn try_lock(&self) -> bool {
        self.mutex.try_lock()
    }

    /// Mirrors `PlatformMonitor::wait(uint64_t millis)`.
    ///
    /// - `millis == 0`: wait indefinitely.
    /// - Returns `0` (`OS_OK`) if notified, `-2` (`OS_TIMEOUT`) on timeout.
    pub fn wait(&self, millis: u64) -> i32 {
        let timeout_ms: u32 = if millis == 0 {
            INFINITE
        } else {
            millis.min(u32::MAX as u64 - 1) as u32
        };
        let ok = unsafe {
            SleepConditionVariableCS(self.cond.get(), self.mutex.raw_cs(), timeout_ms)
        };
        if ok != 0 {
            0
        } else {
            let err = unsafe { GetLastError() };
            if err == ERROR_TIMEOUT { -2 } else { -1 }
        }
    }

    #[inline]
    pub fn notify(&self) {
        unsafe {
            WakeConditionVariable(self.cond.get());
        }
    }

    #[inline]
    pub fn notify_all(&self) {
        unsafe {
            WakeAllConditionVariable(self.cond.get());
        }
    }
}

impl Default for PlatformMonitor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;

    #[test]
    fn test_platform_mutex_and_monitor() {
        let mtx = PlatformMutex::new();
        mtx.lock();
        assert!(mtx.try_lock()); // CRITICAL_SECTION is recursive
        mtx.unlock();
        mtx.unlock();

        let mon = Arc::new(PlatformMonitor::new());
        let ready = Arc::new(AtomicBool::new(false));

        let m2 = Arc::clone(&mon);
        let r2 = Arc::clone(&ready);
        let t = thread::spawn(move || {
            m2.lock();
            r2.store(true, Ordering::Release);
            m2.notify();
            m2.unlock();
        });

        mon.lock();
        while !ready.load(Ordering::Acquire) {
            let _ = mon.wait(100);
        }
        mon.unlock();
        t.join().unwrap();
    }
}

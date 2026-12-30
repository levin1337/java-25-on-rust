//! Port of OpenJDK 25 HotSpot `os/windows/park_windows.hpp` and the
//! `PlatformEvent` / `PlatformParker` implementations in `os_windows.cpp`.
//!
//! Real Win32 event-backed parking primitives (`CreateEventW`, `SetEvent`,
//! `ResetEvent`, `WaitForSingleObject`, `CloseHandle`).

use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, Ordering};

pub type Handle = *mut c_void;

const INFINITE: u32 = 0xFFFF_FFFF;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 0x0000_0102;
const OS_OK: i32 = 0;
const OS_TIMEOUT: i32 = -2;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateEventW(
        lp_event_attributes: *mut c_void,
        b_manual_reset: i32,
        b_initial_state: i32,
        lp_name: *const u16,
    ) -> Handle;
    fn SetEvent(h_event: Handle) -> i32;
    fn ResetEvent(h_event: Handle) -> i32;
    fn WaitForSingleObject(h_handle: Handle, dw_milliseconds: u32) -> u32;
    fn CloseHandle(h_object: Handle) -> i32;
    fn GetLastError() -> u32;
}

/// Port of HotSpot `PlatformEvent` (`park_windows.hpp` / `os_windows.cpp`).
///
/// Uses a cache-line-padded atomic permit `_event` plus a Win32 auto-reset
/// event handle `_park_handle` so uncontended park/unpark stays in userspace.
#[repr(C, align(64))]
pub struct PlatformEvent {
    _cache_pad: [f64; 4],
    event: AtomicI32,
    park_handle: Handle,
}

unsafe impl Send for PlatformEvent {}
unsafe impl Sync for PlatformEvent {}

impl PlatformEvent {
    /// Mirrors `PlatformEvent::PlatformEvent()`.
    pub fn new() -> Self {
        let handle = unsafe { CreateEventW(std::ptr::null_mut(), 0, 0, std::ptr::null()) };
        assert!(
            !handle.is_null(),
            "PlatformEvent CreateEventW failed: {}",
            unsafe { GetLastError() }
        );
        Self {
            _cache_pad: [0.0; 4],
            event: AtomicI32::new(0),
            park_handle: handle,
        }
    }

    #[inline]
    pub fn reset(&self) {
        self.event.store(0, Ordering::SeqCst);
    }

    #[inline]
    pub fn fired(&self) -> i32 {
        self.event.load(Ordering::Acquire)
    }

    /// Mirrors `PlatformEvent::park()`.
    pub fn park(&self) {
        // Fast path: consume an existing permit if available.
        let v = self.event.fetch_sub(1, Ordering::SeqCst);
        if v > 0 {
            // Permit was already present; reset to 0.
            self.event.store(0, Ordering::SeqCst);
            return;
        }
        // Slow path: wait until unpark() sets event > 0 and signals the handle.
        loop {
            let _ = unsafe { WaitForSingleObject(self.park_handle, INFINITE) };
            if self.event.load(Ordering::SeqCst) > 0 {
                self.event.store(0, Ordering::SeqCst);
                return;
            }
        }
    }

    /// Mirrors `PlatformEvent::park(jlong millis)`.
    /// Returns `OS_OK` (0) if unparked, `OS_TIMEOUT` (-2) if timed out.
    pub fn park_millis(&self, millis: i64) -> i32 {
        let v = self.event.fetch_sub(1, Ordering::SeqCst);
        if v > 0 {
            self.event.store(0, Ordering::SeqCst);
            return OS_OK;
        }
        if millis <= 0 {
            self.event.store(0, Ordering::SeqCst);
            return OS_TIMEOUT;
        }
        let wait_ms = millis.min(u32::MAX as i64 - 1) as u32;
        let ret = unsafe { WaitForSingleObject(self.park_handle, wait_ms) };
        let prev = self.event.swap(0, Ordering::SeqCst);
        if ret == WAIT_OBJECT_0 || prev > 0 {
            OS_OK
        } else if ret == WAIT_TIMEOUT {
            OS_TIMEOUT
        } else {
            OS_TIMEOUT
        }
    }

    /// Mirrors `PlatformEvent::park_nanos(jlong nanos)`.
    pub fn park_nanos(&self, nanos: i64) -> i32 {
        if nanos <= 0 {
            return self.park_millis(0);
        }
        let millis = (nanos + 999_999) / 1_000_000;
        self.park_millis(millis)
    }

    /// Mirrors `PlatformEvent::unpark()`.
    pub fn unpark(&self) {
        let prev = self.event.swap(1, Ordering::SeqCst);
        if prev < 0 {
            let ok = unsafe { SetEvent(self.park_handle) };
            debug_assert!(ok != 0, "SetEvent failed: {}", unsafe { GetLastError() });
        }
    }
}

impl Default for PlatformEvent {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for PlatformEvent {
    fn drop(&mut self) {
        if !self.park_handle.is_null() {
            unsafe {
                CloseHandle(self.park_handle);
            }
            self.park_handle = std::ptr::null_mut();
        }
    }
}

/// Port of HotSpot `PlatformParker` (`park_windows.hpp` / `os_windows.cpp`),
/// used by `Unsafe.park` / `Unsafe.unpark` (`java.util.concurrent.locks.LockSupport`).
pub struct PlatformParker {
    park_handle: Handle,
}

unsafe impl Send for PlatformParker {}
unsafe impl Sync for PlatformParker {}

impl PlatformParker {
    /// Mirrors `PlatformParker::PlatformParker()` (manual-reset Win32 Event).
    pub fn new() -> Self {
        let handle = unsafe { CreateEventW(std::ptr::null_mut(), 1, 0, std::ptr::null()) };
        assert!(
            !handle.is_null(),
            "PlatformParker CreateEventW failed: {}",
            unsafe { GetLastError() }
        );
        Self {
            park_handle: handle,
        }
    }

    /// Mirrors `Parker::park(bool isAbsolute, jlong time)`.
    ///
    /// - `time == 0`: wait indefinitely until `unpark()`.
    /// - `is_absolute == false`: relative timeout in nanoseconds.
    /// - `is_absolute == true`: absolute deadline in epoch milliseconds.
    pub fn park(&self, is_absolute: bool, time: i64) {
        if time < 0 || (is_absolute && time == 0) {
            return;
        }
        // Fast check if already signaled.
        if unsafe { WaitForSingleObject(self.park_handle, 0) } == WAIT_OBJECT_0 {
            unsafe {
                ResetEvent(self.park_handle);
            }
            return;
        }

        let wait_ms: u32 = if time == 0 {
            INFINITE
        } else if is_absolute {
            let now_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            let diff = time - now_ms;
            if diff <= 0 {
                return;
            }
            diff.min(u32::MAX as i64 - 1) as u32
        } else {
            let ms = (time + 999_999) / 1_000_000;
            ms.max(1).min(u32::MAX as i64 - 1) as u32
        };

        let _ = unsafe { WaitForSingleObject(self.park_handle, wait_ms) };
        unsafe {
            ResetEvent(self.park_handle);
        }
    }

    /// Mirrors `Parker::unpark()`.
    pub fn unpark(&self) {
        let ok = unsafe { SetEvent(self.park_handle) };
        debug_assert!(ok != 0, "PlatformParker SetEvent failed: {}", unsafe {
            GetLastError()
        });
    }

    #[inline]
    pub fn raw_handle(&self) -> Handle {
        self.park_handle
    }
}

impl Default for PlatformParker {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for PlatformParker {
    fn drop(&mut self) {
        if !self.park_handle.is_null() {
            unsafe {
                CloseHandle(self.park_handle);
            }
            self.park_handle = std::ptr::null_mut();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn test_platform_event_and_parker() {
        let ev = Arc::new(PlatformEvent::new());
        // Pre-unpark permit should allow immediate park without blocking
        ev.unpark();
        assert_eq!(ev.fired(), 1);
        ev.park();
        assert_eq!(ev.fired(), 0);

        // Timed park should return timeout when not unparked
        assert_eq!(ev.park_millis(5), OS_TIMEOUT);

        // Cross-thread unpark
        let ev2 = Arc::clone(&ev);
        let t = thread::spawn(move || {
            thread::sleep(std::time::Duration::from_millis(5));
            ev2.unpark();
        });
        ev.park();
        t.join().unwrap();

        // PlatformParker pre-unpark + cross-thread unpark
        let parker = Arc::new(PlatformParker::new());
        parker.unpark();
        parker.park(false, 0);

        let p2 = Arc::clone(&parker);
        let t2 = thread::spawn(move || {
            thread::sleep(std::time::Duration::from_millis(5));
            p2.unpark();
        });
        parker.park(false, 0);
        t2.join().unwrap();
    }
}

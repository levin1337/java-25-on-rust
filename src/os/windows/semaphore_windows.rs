//! Port of OpenJDK 25 HotSpot `os/windows/semaphore_windows.hpp` and
//! `semaphore_windows.cpp`.
//!
//! Real Win32 counting semaphore backed by `CreateSemaphoreW`, `ReleaseSemaphore`,
//! `WaitForSingleObject`, and `CloseHandle`.

use std::ffi::c_void;

pub type Handle = *mut c_void;

const INFINITE: u32 = 0xFFFF_FFFF;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_FAILED: u32 = 0xFFFF_FFFF;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateSemaphoreW(
        lp_semaphore_attributes: *mut c_void,
        l_initial_count: i32,
        l_maximum_count: i32,
        lp_name: *const u16,
    ) -> Handle;
    fn ReleaseSemaphore(
        h_semaphore: Handle,
        l_release_count: i32,
        lp_previous_count: *mut i32,
    ) -> i32;
    fn WaitForSingleObject(h_handle: Handle, dw_milliseconds: u32) -> u32;
    fn CloseHandle(h_object: Handle) -> i32;
    fn GetLastError() -> u32;
}

/// Port of HotSpot `WindowsSemaphore`.
pub struct WindowsSemaphore {
    semaphore: Handle,
}

unsafe impl Send for WindowsSemaphore {}
unsafe impl Sync for WindowsSemaphore {}

impl WindowsSemaphore {
    /// Mirrors `WindowsSemaphore::WindowsSemaphore(uint value)`.
    pub fn new(value: u32) -> Self {
        let initial = value.min(i32::MAX as u32) as i32;
        let handle = unsafe {
            CreateSemaphoreW(
                std::ptr::null_mut(),
                initial,
                i32::MAX,
                std::ptr::null(),
            )
        };
        assert!(
            !handle.is_null(),
            "CreateSemaphoreW failed with error code: {}",
            unsafe { GetLastError() }
        );
        Self { semaphore: handle }
    }

    /// Mirrors `WindowsSemaphore::signal(uint count = 1)`.
    pub fn signal(&self, count: u32) {
        if count > 0 {
            let ret = unsafe {
                ReleaseSemaphore(
                    self.semaphore,
                    count.min(i32::MAX as u32) as i32,
                    std::ptr::null_mut(),
                )
            };
            debug_assert!(
                ret != 0,
                "ReleaseSemaphore failed with error code: {}",
                unsafe { GetLastError() }
            );
        }
    }

    /// Mirrors `WindowsSemaphore::wait()`.
    pub fn wait(&self) {
        let ret = unsafe { WaitForSingleObject(self.semaphore, INFINITE) };
        debug_assert!(
            ret != WAIT_FAILED,
            "WaitForSingleObject failed with error code: {}",
            unsafe { GetLastError() }
        );
        debug_assert_eq!(ret, WAIT_OBJECT_0);
    }

    /// Mirrors `WindowsSemaphore::trywait()`.
    pub fn trywait(&self) -> bool {
        let ret = unsafe { WaitForSingleObject(self.semaphore, 0) };
        debug_assert!(
            ret != WAIT_FAILED,
            "WaitForSingleObject failed with error code: {}",
            unsafe { GetLastError() }
        );
        ret == WAIT_OBJECT_0
    }

    /// Timed wait in milliseconds; returns true if acquired, false on timeout.
    pub fn timedwait(&self, millis: u32) -> bool {
        let ret = unsafe { WaitForSingleObject(self.semaphore, millis) };
        ret == WAIT_OBJECT_0
    }

    /// Raw Win32 handle.
    #[inline]
    pub fn raw_handle(&self) -> Handle {
        self.semaphore
    }
}

impl Drop for WindowsSemaphore {
    fn drop(&mut self) {
        if !self.semaphore.is_null() {
            unsafe {
                CloseHandle(self.semaphore);
            }
            self.semaphore = std::ptr::null_mut();
        }
    }
}

/// Mirrors `typedef WindowsSemaphore SemaphoreImpl;`.
pub type SemaphoreImpl = WindowsSemaphore;

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn test_windows_semaphore_basic_and_cross_thread() {
        let sem = Arc::new(WindowsSemaphore::new(0));
        assert!(!sem.trywait());

        sem.signal(2);
        assert!(sem.trywait());
        assert!(sem.trywait());
        assert!(!sem.trywait());

        let sem2 = Arc::clone(&sem);
        let t = thread::spawn(move || {
            sem2.signal(1);
        });
        sem.wait();
        t.join().unwrap();
    }
}

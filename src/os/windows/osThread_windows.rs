//! Port of OpenJDK 25 HotSpot `os/windows/osThread_windows.hpp` and
//! `osThread_windows.cpp`.
//!
//! Per-thread Windows OS state: Win32 thread ID, thread handle, and
//! interrupt event handle (signaled on `Thread.interrupt()` for `Process.waitFor`).

use std::ffi::c_void;

pub type ThreadId = u32;
pub type Handle = *mut c_void;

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
    fn CloseHandle(h_object: Handle) -> i32;
    fn GetCurrentThreadId() -> u32;
}

/// Port of HotSpot `ThreadState` (`osThreadBase.hpp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadState {
    Allocating,
    Initialized,
    Runnable,
    MonitorWait,
    CondvarWait,
    ObjectWait,
    Breakpoint,
    Sleeping,
    Zombie,
}

/// Port of HotSpot `OSThread` (`osThread_windows.hpp`).
pub struct OSThread {
    state: ThreadState,
    thread_id: ThreadId,
    thread_handle: Handle,
    interrupt_event: Handle,
    interrupted: bool,
}

unsafe impl Send for OSThread {}
unsafe impl Sync for OSThread {}

impl OSThread {
    /// Mirrors `OSThread::OSThread()`.
    pub fn new() -> Self {
        Self {
            state: ThreadState::Allocating,
            thread_id: 0,
            thread_handle: std::ptr::null_mut(),
            interrupt_event: std::ptr::null_mut(),
            interrupted: false,
        }
    }

    /// Creates an `OSThread` initialized for the calling Windows thread with
    /// an allocated manual-reset interrupt event.
    pub fn new_for_current_thread() -> Self {
        let tid = unsafe { GetCurrentThreadId() };
        let ev = unsafe { CreateEventW(std::ptr::null_mut(), 1, 0, std::ptr::null()) };
        Self {
            state: ThreadState::Runnable,
            thread_id: tid,
            thread_handle: std::ptr::null_mut(),
            interrupt_event: ev,
            interrupted: false,
        }
    }

    #[inline]
    pub fn get_state(&self) -> ThreadState {
        self.state
    }

    #[inline]
    pub fn set_state(&mut self, state: ThreadState) {
        self.state = state;
    }

    #[inline]
    pub fn thread_id(&self) -> ThreadId {
        self.thread_id
    }

    #[inline]
    pub fn set_thread_id(&mut self, id: ThreadId) {
        self.thread_id = id;
    }

    #[inline]
    pub fn thread_handle(&self) -> Handle {
        self.thread_handle
    }

    #[inline]
    pub fn set_thread_handle(&mut self, handle: Handle) {
        self.thread_handle = handle;
    }

    #[inline]
    pub fn interrupt_event(&self) -> Handle {
        self.interrupt_event
    }

    #[inline]
    pub fn set_interrupt_event(&mut self, interrupt_event: Handle) {
        self.interrupt_event = interrupt_event;
    }

    #[inline]
    pub fn is_interrupted(&self) -> bool {
        self.interrupted
    }

    /// Mirrors `OSThread::set_interrupted(bool z)` (`osThread_windows.cpp`).
    pub fn set_interrupted(&mut self, z: bool) {
        self.interrupted = z;
        if !self.interrupt_event.is_null() {
            unsafe {
                if z {
                    SetEvent(self.interrupt_event);
                } else {
                    ResetEvent(self.interrupt_event);
                }
            }
        }
    }

    #[inline]
    pub fn thread_id_for_printing(&self) -> usize {
        self.thread_id as usize
    }
}

impl Default for OSThread {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for OSThread {
    fn drop(&mut self) {
        if !self.interrupt_event.is_null() {
            unsafe {
                CloseHandle(self.interrupt_event);
            }
            self.interrupt_event = std::ptr::null_mut();
        }
    }
}

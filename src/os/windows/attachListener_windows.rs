//! Port of OpenJDK 25 HotSpot `os/windows/attachListener_windows.cpp`.
//!
//! Windows Attach API listener using Win32 Named Pipes (`CreateFileW`, `ReadFile`,
//! `WriteFile`, `FlushFileBuffers`) and a synchronized request queue for
//! `JVM_EnqueueOperation` (v1) and `JVM_EnqueueOperation_v2` (v2).

use std::collections::VecDeque;
use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::sync::{Mutex, OnceLock};

use super::semaphore_windows::WindowsSemaphore;

pub type Handle = *mut c_void;

const INVALID_HANDLE_VALUE: Handle = (-1isize) as Handle;
const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const OPEN_EXISTING: u32 = 3;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateFileW(
        lp_file_name: *const u16,
        dw_desired_access: u32,
        dw_share_mode: u32,
        lp_security_attributes: *mut c_void,
        dw_creation_disposition: u32,
        dw_flags_and_attributes: u32,
        h_template_file: Handle,
    ) -> Handle;
    fn ReadFile(
        h_file: Handle,
        lp_buffer: *mut u8,
        n_number_of_bytes_to_read: u32,
        lp_number_of_bytes_read: *mut u32,
        lp_overlapped: *mut c_void,
    ) -> i32;
    fn WriteFile(
        h_file: Handle,
        lp_buffer: *const u8,
        n_number_of_bytes_to_write: u32,
        lp_number_of_bytes_written: *mut u32,
        lp_overlapped: *mut c_void,
    ) -> i32;
    fn FlushFileBuffers(h_file: Handle) -> i32;
    fn CloseHandle(h_object: Handle) -> i32;
}

/// Port of `PipeChannel` (`attachListener_windows.cpp`).
pub struct PipeChannel {
    h_pipe: Handle,
}

unsafe impl Send for PipeChannel {}

impl PipeChannel {
    pub fn new() -> Self {
        Self {
            h_pipe: INVALID_HANDLE_VALUE,
        }
    }

    #[inline]
    pub fn opened(&self) -> bool {
        self.h_pipe != INVALID_HANDLE_VALUE && !self.h_pipe.is_null()
    }

    pub fn open(&mut self, pipe_name: &str, write_only: bool) -> bool {
        self.close();
        let wide: Vec<u16> = std::ffi::OsStr::new(pipe_name)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let access = GENERIC_WRITE | if write_only { 0 } else { GENERIC_READ };
        let h = unsafe {
            CreateFileW(
                wide.as_ptr(),
                access,
                0,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            )
        };
        if h == INVALID_HANDLE_VALUE || h.is_null() {
            return false;
        }
        self.h_pipe = h;
        true
    }

    pub fn read(&mut self, buf: &mut [u8]) -> i32 {
        if !self.opened() {
            return -1;
        }
        let mut nread: u32 = 0;
        let ok = unsafe {
            ReadFile(
                self.h_pipe,
                buf.as_mut_ptr(),
                buf.len().min(u32::MAX as usize) as u32,
                &mut nread,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 { -1 } else { nread as i32 }
    }

    pub fn write(&mut self, buf: &[u8]) -> i32 {
        if !self.opened() {
            return -1;
        }
        let mut nwritten: u32 = 0;
        let ok = unsafe {
            WriteFile(
                self.h_pipe,
                buf.as_ptr(),
                buf.len().min(u32::MAX as usize) as u32,
                &mut nwritten,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 { -1 } else { nwritten as i32 }
    }

    pub fn flush(&mut self) {
        if self.opened() {
            unsafe {
                FlushFileBuffers(self.h_pipe);
            }
        }
    }

    pub fn close(&mut self) {
        if self.opened() {
            unsafe {
                FlushFileBuffers(self.h_pipe);
                CloseHandle(self.h_pipe);
            }
            self.h_pipe = INVALID_HANDLE_VALUE;
        }
    }
}

impl Default for PipeChannel {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for PipeChannel {
    fn drop(&mut self) {
        self.close();
    }
}

/// Port of `Win32AttachOperation` (`attachListener_windows.cpp`).
#[derive(Debug, Clone)]
pub struct Win32AttachOperation {
    pub cmd: String,
    pub args: [String; 3],
    pub pipe_name: String,
    pub is_v2: bool,
}

impl Win32AttachOperation {
    pub fn complete(&self, result: i32, payload: &[u8]) -> bool {
        let mut ch = PipeChannel::new();
        if !ch.open(&self.pipe_name, true) {
            return false;
        }
        let header = format!("{}\n", result);
        if ch.write(header.as_bytes()) < 0 {
            return false;
        }
        if !payload.is_empty() && ch.write(payload) < 0 {
            return false;
        }
        ch.flush();
        ch.close();
        true
    }
}

struct AttachQueue {
    queue: Mutex<VecDeque<Win32AttachOperation>>,
    wakeup: WindowsSemaphore,
}

static ATTACH_QUEUE: OnceLock<AttachQueue> = OnceLock::new();

fn queue() -> &'static AttachQueue {
    ATTACH_QUEUE.get_or_init(|| AttachQueue {
        queue: Mutex::new(VecDeque::new()),
        wakeup: WindowsSemaphore::new(0),
    })
}

/// Port of HotSpot `Win32AttachListener` (`attachListener_windows.cpp`).
pub struct Win32AttachListener;

impl Win32AttachListener {
    pub fn init() -> i32 {
        let _ = queue();
        0
    }

    /// Mirrors `Win32AttachListener::enqueue` (Attach API v1).
    pub fn enqueue(
        cmd: &str,
        arg0: &str,
        arg1: &str,
        arg2: &str,
        pipe_name: &str,
    ) -> i32 {
        let op = Win32AttachOperation {
            cmd: cmd.to_string(),
            args: [arg0.to_string(), arg1.to_string(), arg2.to_string()],
            pipe_name: pipe_name.to_string(),
            is_v2: false,
        };
        let q = queue();
        q.queue.lock().unwrap().push_back(op);
        q.wakeup.signal(1);
        0
    }

    /// Mirrors `Win32AttachListener::enqueue_v2` (Attach API v2).
    pub fn enqueue_v2(pipe_name: &str) -> i32 {
        let op = Win32AttachOperation {
            cmd: String::new(),
            args: [String::new(), String::new(), String::new()],
            pipe_name: pipe_name.to_string(),
            is_v2: true,
        };
        let q = queue();
        q.queue.lock().unwrap().push_back(op);
        q.wakeup.signal(1);
        0
    }

    /// Mirrors `Win32AttachListener::dequeue()` (blocks until an operation arrives).
    pub fn dequeue() -> Option<Win32AttachOperation> {
        let q = queue();
        q.wakeup.wait();
        q.queue.lock().unwrap().pop_front()
    }

    /// Non-blocking dequeue variant.
    pub fn try_dequeue() -> Option<Win32AttachOperation> {
        let q = queue();
        if q.wakeup.trywait() {
            q.queue.lock().unwrap().pop_front()
        } else {
            None
        }
    }
}

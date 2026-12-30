//! Port of OpenJDK 25 HotSpot `os_cpu/windows_x86/javaThread_windows_x86.hpp`
//! and `javaThread_windows_x86.cpp`.
//!
//! Windows x86_64 platform-dependent JavaThread frame anchor, callee-saved
//! RSI/RDI slots (used by StubGenerator), and top-frame extraction for
//! signal handlers / async profiling.

use std::ffi::c_void;
use std::mem::offset_of;

use super::os_windows_x86::{ContextX64, Frame, OsWindowsX86};

/// Mirrors HotSpot `JavaFrameAnchor` for x86_64.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct JavaFrameAnchor {
    pub last_java_sp: *mut isize,
    pub last_java_pc: *const u8,
    pub last_java_fp: *mut isize,
}

impl JavaFrameAnchor {
    #[inline]
    pub fn clear(&mut self) {
        self.last_java_sp = std::ptr::null_mut();
        self.last_java_pc = std::ptr::null();
        self.last_java_fp = std::ptr::null_mut();
    }

    #[inline]
    pub fn has_last_java_frame(&self) -> bool {
        !self.last_java_sp.is_null()
    }

    #[inline]
    pub fn walkable(&self) -> bool {
        !self.last_java_sp.is_null() && !self.last_java_pc.is_null()
    }

    #[inline]
    pub const fn last_java_sp_offset() -> usize {
        offset_of!(Self, last_java_sp)
    }

    #[inline]
    pub const fn last_java_pc_offset() -> usize {
        offset_of!(Self, last_java_pc)
    }

    #[inline]
    pub const fn last_java_fp_offset() -> usize {
        offset_of!(Self, last_java_fp)
    }
}

/// Platform-dependent Windows x86_64 state embedded in `JavaThread`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct JavaThreadWindowsX86 {
    pub anchor: JavaFrameAnchor,
    /// On Windows x64, RSI and RDI are callee-saved; StubGenerator saves them here.
    pub windows_saved_rsi: usize,
    pub windows_saved_rdi: usize,
}

impl Default for JavaThreadWindowsX86 {
    fn default() -> Self {
        let mut s = Self {
            anchor: JavaFrameAnchor::default(),
            windows_saved_rsi: 0,
            windows_saved_rdi: 0,
        };
        s.pd_initialize();
        s
    }
}

impl JavaThreadWindowsX86 {
    #[inline]
    pub fn pd_initialize(&mut self) {
        self.anchor.clear();
        self.windows_saved_rsi = 0;
        self.windows_saved_rdi = 0;
    }

    #[inline]
    pub fn has_last_java_frame(&self) -> bool {
        self.anchor.has_last_java_frame()
    }

    /// Mirrors `JavaThread::pd_last_frame()`.
    pub fn pd_last_frame(&self) -> Option<Frame> {
        if !self.anchor.walkable() {
            return None;
        }
        Some(Frame {
            sp: self.anchor.last_java_sp,
            fp: self.anchor.last_java_fp,
            pc: self.anchor.last_java_pc,
        })
    }

    #[inline]
    pub const fn last_java_fp_offset() -> usize {
        offset_of!(Self, anchor) + JavaFrameAnchor::last_java_fp_offset()
    }

    #[inline]
    pub const fn windows_saved_rsi_offset() -> usize {
        offset_of!(Self, windows_saved_rsi)
    }

    #[inline]
    pub const fn windows_saved_rdi_offset() -> usize {
        offset_of!(Self, windows_saved_rdi)
    }

    /// Mirrors `JavaThread::pd_get_top_frame_for_signal_handler`.
    pub fn pd_get_top_frame_for_signal_handler(
        &self,
        ucontext: *const c_void,
        is_in_java: bool,
    ) -> Option<Frame> {
        self.pd_get_top_frame(ucontext, is_in_java)
    }

    /// Mirrors `JavaThread::pd_get_top_frame_for_profiling`.
    pub fn pd_get_top_frame_for_profiling(
        &self,
        ucontext: *const c_void,
        is_in_java: bool,
    ) -> Option<Frame> {
        self.pd_get_top_frame(ucontext, is_in_java)
    }

    /// Mirrors `JavaThread::pd_get_top_frame`.
    fn pd_get_top_frame(&self, ucontext: *const c_void, is_in_java: bool) -> Option<Frame> {
        if self.anchor.has_last_java_frame() && self.anchor.walkable() {
            return self.pd_last_frame();
        }
        if is_in_java && !ucontext.is_null() {
            let ret_frame = unsafe {
                OsWindowsX86::fetch_frame_from_context(ucontext as *const ContextX64)
            };
            if ret_frame.pc.is_null() || ret_frame.sp.is_null() {
                return None;
            }
            return Some(ret_frame);
        }
        None
    }

    /// Mirrors `JavaThread::cache_global_variables()`.
    #[inline]
    pub fn cache_global_variables() {}
}

//! Port of OpenJDK 25 HotSpot `os/windows/vmError_windows.cpp`.
//!
//! Windows crash handling: secondary unhandled exception filter, CDS archive
//! in-page fault hint, `RaiseFailFastException`, and assert-poison detection.

use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::os_cpu::windows_x86::os_windows_x86::ContextX64;

pub const EXCEPTION_CONTINUE_SEARCH: i32 = 0;
pub const EXCEPTION_ACCESS_VIOLATION: u32 = 0xC000_0005;
pub const EXCEPTION_IN_PAGE_ERROR: u32 = 0xC000_0006;
pub const FAIL_FAST_GENERATE_EXCEPTION_ADDRESS: u32 = 0x0000_0001;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ExceptionRecord {
    pub exception_code: u32,
    pub exception_flags: u32,
    pub exception_record: *const ExceptionRecord,
    pub exception_address: *const c_void,
    pub number_parameters: u32,
    pub exception_information: [usize; 15],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionPointers {
    pub exception_record: *mut ExceptionRecord,
    pub context_record: *mut ContextX64,
}

pub type TopLevelExceptionFilter =
    Option<unsafe extern "system" fn(*const ExceptionPointers) -> i32>;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetUnhandledExceptionFilter(
        lp_top_level_exception_filter: TopLevelExceptionFilter,
    ) -> TopLevelExceptionFilter;
    fn RaiseFailFastException(
        p_exception_record: *const ExceptionRecord,
        p_context_record: *const ContextX64,
        dw_flags: u32,
    );
}

static ASSERT_POISON_READ_ONLY: AtomicUsize = AtomicUsize::new(0);

/// Secondary crash handler installed by `VMError::install_secondary_signal_handler()`.
unsafe extern "system" fn crash_handler(exception_info: *const ExceptionPointers) -> i32 {
    if !exception_info.is_null() {
        let ep = unsafe { &*exception_info };
        if !ep.exception_record.is_null() {
            let code = unsafe { (*ep.exception_record).exception_code };
            eprintln!(
                "# A fatal error has been detected by the Java Runtime Environment: exception 0x{:08x}",
                code
            );
        }
    }
    EXCEPTION_CONTINUE_SEARCH
}

/// Port of HotSpot `VMError` Windows-specific methods.
pub struct VMErrorWindows;

impl VMErrorWindows {
    /// Mirrors `VMError::install_secondary_signal_handler()`.
    pub fn install_secondary_signal_handler() {
        unsafe {
            SetUnhandledExceptionFilter(Some(crash_handler));
        }
    }

    /// Mirrors `VMError::check_failing_cds_access(outputStream*, const void* siginfo)`.
    pub fn check_failing_cds_access(
        siginfo: Option<&ExceptionRecord>,
        is_in_shared_metaspace: impl FnOnce(usize) -> bool,
    ) -> Option<&'static str> {
        let er = siginfo?;
        if er.exception_code == EXCEPTION_IN_PAGE_ERROR && er.number_parameters >= 2 {
            let fault_addr = er.exception_information[1];
            if fault_addr != 0 && is_in_shared_metaspace(fault_addr) {
                return Some(
                    "Error accessing class data sharing archive. \
                     Mapped file inaccessible during execution, possible disk/network problem.",
                );
            }
        }
        None
    }

    /// Mirrors `VMError::reporting_started()` (no-op on Windows).
    #[inline]
    pub fn reporting_started() {}

    /// Mirrors `VMError::interrupt_reporting_thread()` (no-op on Windows).
    #[inline]
    pub fn interrupt_reporting_thread() {}

    /// Mirrors `VMError::raise_fail_fast(const void* exrecord, const void* context)`.
    pub fn raise_fail_fast(
        exrecord: Option<&ExceptionRecord>,
        context: Option<&ContextX64>,
    ) -> ! {
        let flags = if exrecord.is_none() {
            FAIL_FAST_GENERATE_EXCEPTION_ADDRESS
        } else {
            0
        };
        let er_ptr = exrecord
            .map(|r| r as *const ExceptionRecord)
            .unwrap_or(std::ptr::null());
        let ctx_ptr = context
            .map(|c| c as *const ContextX64)
            .unwrap_or(std::ptr::null());
        unsafe {
            RaiseFailFastException(er_ptr, ctx_ptr, flags);
        }
        std::process::abort()
    }

    /// Registers the read-only assert poison page address for `was_assert_poison_crash`.
    #[inline]
    pub fn set_assert_poison_address(addr: usize) {
        ASSERT_POISON_READ_ONLY.store(addr, Ordering::Release);
    }

    /// Mirrors `VMError::was_assert_poison_crash(const void* siginfo)`.
    pub fn was_assert_poison_crash(siginfo: Option<&ExceptionRecord>) -> bool {
        let Some(er) = siginfo else {
            return false;
        };
        let poison = ASSERT_POISON_READ_ONLY.load(Ordering::Acquire);
        if poison == 0 {
            return false;
        }
        er.exception_code == EXCEPTION_ACCESS_VIOLATION
            && er.number_parameters >= 2
            && er.exception_information[1] == poison
    }
}

//! Port of OpenJDK 25 HotSpot `os_cpu/windows_x86/os_windows_x86.cpp` and
//! `os_windows_x86.inline.hpp`.
//!
//! Windows x86_64 OS+CPU services:
//! - x64 `CONTEXT` structure & register/XMM formatting (`print_context`, `print_register_info`)
//! - `fetch_frame_from_context`, `fetch_bcp_from_context`
//! - `handle_FLT_exception` (MXCSR restoration on Win64 FP exceptions)
//! - `register_code_area` via `RtlAddFunctionTable`
//! - `rdtsc`, `SpinPause`, `cpu_microcode_revision` (Win32 Registry), `extra_bang_size_in_bytes`

use std::fmt::Write;

use super::assembler_windows_x86::MacroAssemblerWindowsX86;
use super::unwind_windows_x86::{DynamicCodeData, RuntimeFunction, UnwindInfoEhOnly};
use super::vm_version_windows_x86::VM_Version;

/// Default Win64 MXCSR value (`INITIAL_MXCSR` in `winnt.h`).
pub const INITIAL_MXCSR: u32 = 0x1F80;

// Win32 floating-point exception codes (`winnt.h`).
pub const EXCEPTION_FLT_DENORMAL_OPERAND: u32 = 0xC000_008D;
pub const EXCEPTION_FLT_DIVIDE_BY_ZERO: u32 = 0xC000_008E;
pub const EXCEPTION_FLT_INEXACT_RESULT: u32 = 0xC000_008F;
pub const EXCEPTION_FLT_INVALID_OPERATION: u32 = 0xC000_0090;
pub const EXCEPTION_FLT_OVERFLOW: u32 = 0xC000_0091;
pub const EXCEPTION_FLT_STACK_CHECK: u32 = 0xC000_0092;
pub const EXCEPTION_FLT_UNDERFLOW: u32 = 0xC000_0093;

const HKEY_LOCAL_MACHINE: usize = 0x8000_0002;
const KEY_READ: u32 = 0x0002_0019;
const ERROR_SUCCESS: u32 = 0;

/// 128-bit XMM register (`M128A` in `winnt.h`).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct M128A {
    pub low: u64,
    pub high: i64,
}

/// Windows x64 `CONTEXT` structure (`winnt.h`, 1232 bytes, 16-byte aligned).
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy)]
pub struct ContextX64 {
    pub p1_home: u64,
    pub p2_home: u64,
    pub p3_home: u64,
    pub p4_home: u64,
    pub p5_home: u64,
    pub p6_home: u64,

    pub context_flags: u32,
    pub mx_csr: u32,

    pub seg_cs: u16,
    pub seg_ds: u16,
    pub seg_es: u16,
    pub seg_fs: u16,
    pub seg_gs: u16,
    pub seg_ss: u16,
    pub e_flags: u32,

    pub dr0: u64,
    pub dr1: u64,
    pub dr2: u64,
    pub dr3: u64,
    pub dr6: u64,
    pub dr7: u64,

    pub rax: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rbx: u64,
    pub rsp: u64,
    pub rbp: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,

    pub rip: u64,

    // XMM_SAVE_AREA32 header (160 bytes before Xmm0)
    pub flt_save_header: [u8; 160],
    pub xmm: [M128A; 16],
    pub flt_save_reserved: [u8; 96],

    pub vector_register: [M128A; 26],
    pub vector_control: u64,

    pub debug_control: u64,
    pub last_branch_to_rip: u64,
    pub last_branch_from_rip: u64,
    pub last_exception_to_rip: u64,
    pub last_exception_from_rip: u64,
}

impl Default for ContextX64 {
    fn default() -> Self {
        // SAFETY: ContextX64 is plain old data; all-zeros is valid.
        unsafe { std::mem::zeroed() }
    }
}

/// Lightweight stack frame descriptor returned by `fetch_frame_from_context`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    pub sp: *mut isize,
    pub fp: *mut isize,
    pub pc: *const u8,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            sp: std::ptr::null_mut(),
            fp: std::ptr::null_mut(),
            pc: std::ptr::null(),
        }
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn RtlAddFunctionTable(
        function_table: *mut RuntimeFunction,
        entry_count: u32,
        base_address: u64,
    ) -> u8;
    fn RtlDeleteFunctionTable(function_table: *mut RuntimeFunction) -> u8;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegOpenKeyExA(
        h_key: usize,
        lp_sub_key: *const u8,
        ul_options: u32,
        sam_desired: u32,
        phk_result: *mut usize,
    ) -> u32;
    fn RegQueryValueExA(
        h_key: usize,
        lp_value_name: *const u8,
        lp_reserved: *mut u32,
        lp_type: *mut u32,
        lp_data: *mut u8,
        lpcb_data: *mut u32,
    ) -> u32;
    fn RegCloseKey(h_key: usize) -> u32;
}

/// Port of HotSpot `os` Windows x86_64 methods.
pub struct OsWindowsX86;

impl OsWindowsX86 {
    /// Mirrors `os::rdtsc()` (`os_windows_x86.inline.hpp`).
    #[inline]
    pub fn rdtsc() -> i64 {
        #[cfg(target_arch = "x86_64")]
        {
            #[allow(unused_unsafe)]
            unsafe {
                core::arch::x86_64::_rdtsc() as i64
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            0
        }
    }

    /// Mirrors `SpinPause()` (`os_windows_x86.cpp`).
    #[inline]
    pub fn spin_pause() -> i32 {
        #[cfg(target_arch = "x86_64")]
        {
            #[allow(unused_unsafe)]
            unsafe {
                core::arch::x86_64::_mm_pause();
            }
        }
        0
    }

    /// Mirrors `os::win32::register_code_area(char* low, char* high)`.
    ///
    /// Populates `dcd` (placed inside `[low, high)`) with a jump trampoline to
    /// `handler_fn`, an `UNWIND_INFO_EH_ONLY`, and a `RUNTIME_FUNCTION`, then
    /// registers it via `RtlAddFunctionTable`.
    pub unsafe fn register_code_area(
        low: *mut u8,
        high: *mut u8,
        dcd: *mut DynamicCodeData,
        handler_fn: usize,
    ) -> bool {
        if low.is_null() || high.is_null() || dcd.is_null() || (high as usize) <= (low as usize) {
            return false;
        }
        unsafe {
            let dcd_ref = &mut *dcd;
            MacroAssemblerWindowsX86::emit_far_jump_r10(
                &mut dcd_ref.exception_handler_instr,
                handler_fn,
            );

            let instr_rva = (dcd_ref.exception_handler_instr.as_ptr() as usize)
                .wrapping_sub(low as usize) as u32;
            dcd_ref.unw = UnwindInfoEhOnly::new_eh_only(instr_rva);

            let unw_rva = (&dcd_ref.unw as *const UnwindInfoEhOnly as usize)
                .wrapping_sub(low as usize) as u32;
            dcd_ref.rt = RuntimeFunction {
                begin_address: 0,
                end_address: (high as usize - low as usize) as u32,
                unwind_data: unw_rva,
            };

            RtlAddFunctionTable(&mut dcd_ref.rt as *mut RuntimeFunction, 1, low as u64) != 0
        }
    }

    /// Unregisters a previously registered dynamic code area.
    pub unsafe fn unregister_code_area(dcd: *mut DynamicCodeData) -> bool {
        if dcd.is_null() {
            return false;
        }
        unsafe { RtlDeleteFunctionTable(&mut (*dcd).rt as *mut RuntimeFunction) != 0 }
    }

    /// Mirrors `handle_FLT_exception` (`os_windows_x86.cpp`).
    ///
    /// Restores MXCSR to `INITIAL_MXCSR` when a native library clobbered the
    /// SSE control word and triggered a floating-point exception.
    pub fn handle_flt_exception(
        exception_code: u32,
        ctx: &mut ContextX64,
        enable_x86_ecore_opts: bool,
    ) -> bool {
        match exception_code {
            EXCEPTION_FLT_DENORMAL_OPERAND
            | EXCEPTION_FLT_DIVIDE_BY_ZERO
            | EXCEPTION_FLT_INEXACT_RESULT
            | EXCEPTION_FLT_INVALID_OPERATION
            | EXCEPTION_FLT_OVERFLOW
            | EXCEPTION_FLT_STACK_CHECK
            | EXCEPTION_FLT_UNDERFLOW => {
                let mut mxcsr = INITIAL_MXCSR;
                if enable_x86_ecore_opts {
                    mxcsr |= 0x3F;
                }
                if mxcsr != ctx.mx_csr {
                    ctx.mx_csr = mxcsr;
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    /// Mirrors `os::fetch_frame_from_context(const void*, intptr_t**, intptr_t**)`.
    pub unsafe fn fetch_frame_parts_from_context(
        uc: *const ContextX64,
    ) -> (*const u8, *mut isize, *mut isize) {
        if uc.is_null() {
            return (std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut());
        }
        unsafe {
            let c = &*uc;
            (c.rip as *const u8, c.rsp as *mut isize, c.rbp as *mut isize)
        }
    }

    /// Mirrors `os::fetch_frame_from_context(const void*)`.
    pub unsafe fn fetch_frame_from_context(uc: *const ContextX64) -> Frame {
        let (pc, sp, fp) = unsafe { Self::fetch_frame_parts_from_context(uc) };
        Frame { sp, fp, pc }
    }

    /// Mirrors `os::fetch_bcp_from_context(const void*)` (R13 holds BCP on x86_64).
    pub unsafe fn fetch_bcp_from_context(uc: *const ContextX64) -> *mut isize {
        if uc.is_null() {
            return std::ptr::null_mut();
        }
        unsafe { (*uc).r13 as *mut isize }
    }

    /// Mirrors `os::print_context(outputStream*, const void*)`.
    pub fn format_context(uc: &ContextX64) -> String {
        let mut out = String::with_capacity(1024);
        let _ = writeln!(out, "Registers:");
        let _ = writeln!(
            out,
            "RAX=0x{:016x}, RBX=0x{:016x}, RCX=0x{:016x}, RDX=0x{:016x}",
            uc.rax, uc.rbx, uc.rcx, uc.rdx
        );
        let _ = writeln!(
            out,
            "RSP=0x{:016x}, RBP=0x{:016x}, RSI=0x{:016x}, RDI=0x{:016x}",
            uc.rsp, uc.rbp, uc.rsi, uc.rdi
        );
        let _ = writeln!(
            out,
            "R8 =0x{:016x}, R9 =0x{:016x}, R10=0x{:016x}, R11=0x{:016x}",
            uc.r8, uc.r9, uc.r10, uc.r11
        );
        let _ = writeln!(
            out,
            "R12=0x{:016x}, R13=0x{:016x}, R14=0x{:016x}, R15=0x{:016x}",
            uc.r12, uc.r13, uc.r14, uc.r15
        );
        let _ = writeln!(out, "RIP=0x{:016x}, EFLAGS=0x{:08x}\n", uc.rip, uc.e_flags);
        for (i, xmm) in uc.xmm.iter().enumerate() {
            let _ = writeln!(out, "XMM[{}]=0x{:016x} 0x{:016x}", i, xmm.high as u64, xmm.low);
        }
        let _ = writeln!(out, "  MXCSR=0x{:08x}", uc.mx_csr);
        out
    }

    /// Mirrors `os::print_register_info` — returns `(name, value)` for register index `0..16`.
    pub fn register_info(uc: &ContextX64, index: usize) -> Option<(&'static str, u64)> {
        match index {
            0 => Some(("RAX", uc.rax)),
            1 => Some(("RBX", uc.rbx)),
            2 => Some(("RCX", uc.rcx)),
            3 => Some(("RDX", uc.rdx)),
            4 => Some(("RSP", uc.rsp)),
            5 => Some(("RBP", uc.rbp)),
            6 => Some(("RSI", uc.rsi)),
            7 => Some(("RDI", uc.rdi)),
            8 => Some(("R8 ", uc.r8)),
            9 => Some(("R9 ", uc.r9)),
            10 => Some(("R10", uc.r10)),
            11 => Some(("R11", uc.r11)),
            12 => Some(("R12", uc.r12)),
            13 => Some(("R13", uc.r13)),
            14 => Some(("R14", uc.r14)),
            15 => Some(("R15", uc.r15)),
            _ => None,
        }
    }

    /// Mirrors `os::cpu_microcode_revision()` via Windows Registry
    /// (`HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0\Update Revision`).
    pub fn cpu_microcode_revision() -> u32 {
        let subkey = b"HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0\0";
        let value_name = b"Update Revision\0";
        let mut hkey: usize = 0;
        let status = unsafe {
            RegOpenKeyExA(
                HKEY_LOCAL_MACHINE,
                subkey.as_ptr(),
                0,
                KEY_READ,
                &mut hkey,
            )
        };
        if status != ERROR_SUCCESS {
            return 0;
        }
        let mut data = [0u8; 8];
        let mut size = data.len() as u32;
        let mut result = 0u32;
        let qstatus = unsafe {
            RegQueryValueExA(
                hkey,
                value_name.as_ptr(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                data.as_mut_ptr(),
                &mut size,
            )
        };
        if qstatus == ERROR_SUCCESS {
            if size == 4 {
                result = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
            } else if size == 8 {
                result = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
            }
        }
        unsafe {
            RegCloseKey(hkey);
        }
        result
    }

    /// Mirrors `os::setup_fpu()` (no-op on Win64).
    #[inline]
    pub fn setup_fpu() {}

    /// Mirrors `os::extra_bang_size_in_bytes()` (JDK-8050147: full L1 cache line).
    #[inline]
    pub fn extra_bang_size_in_bytes() -> usize {
        VM_Version::L1_line_size()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rdtsc_and_context() {
        let t1 = OsWindowsX86::rdtsc();
        let _ = OsWindowsX86::spin_pause();
        let t2 = OsWindowsX86::rdtsc();
        assert!(t2 >= t1);

        let mut ctx = ContextX64::default();
        ctx.rax = 0x1122_3344_5566_7788;
        ctx.rip = 0x0000_7FF7_0000_1000;
        ctx.mx_csr = 0x0000;
        assert!(OsWindowsX86::handle_flt_exception(
            EXCEPTION_FLT_DIVIDE_BY_ZERO,
            &mut ctx,
            false
        ));
        assert_eq!(ctx.mx_csr, INITIAL_MXCSR);
        let formatted = OsWindowsX86::format_context(&ctx);
        assert!(formatted.contains("RAX=0x1122334455667788"));
        assert!(formatted.contains("MXCSR=0x00001f80"));
        assert!(OsWindowsX86::extra_bang_size_in_bytes() >= 32);
    }
}

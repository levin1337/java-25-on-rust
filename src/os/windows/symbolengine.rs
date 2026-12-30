//! Port of OpenJDK 25 HotSpot `os/windows/symbolengine.hpp` and `symbolengine.cpp`.
//!
//! Symbol resolution, demangling, and source line lookup backed by `WindowsDbgHelp`.

use std::ffi::{CStr, c_char, c_void};
use std::sync::atomic::{AtomicBool, Ordering};

use super::windbghelp::{
    Handle, ImagehlpSymbol64, SYMOPT_DEFERRED_LOADS, SYMOPT_LOAD_LINES, SYMOPT_UNDNAME,
    UNDNAME_COMPLETE, WindowsDbgHelp,
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> Handle;
}

static SYM_INITIALIZED: AtomicBool = AtomicBool::new(false);

fn ensure_initialized() -> bool {
    if SYM_INITIALIZED.load(Ordering::Acquire) {
        return true;
    }
    WindowsDbgHelp::pre_initialize();
    let opts = WindowsDbgHelp::sym_get_options();
    WindowsDbgHelp::sym_set_options(opts | SYMOPT_UNDNAME | SYMOPT_DEFERRED_LOADS | SYMOPT_LOAD_LINES);
    let ok = WindowsDbgHelp::sym_initialize(unsafe { GetCurrentProcess() }, None, true);
    if ok {
        SYM_INITIALIZED.store(true, Ordering::Release);
    }
    ok
}

/// Port of HotSpot `SymbolEngine` namespace (`symbolengine.hpp`).
pub struct SymbolEngine;

impl SymbolEngine {
    pub fn pre_initialize() {
        WindowsDbgHelp::pre_initialize();
    }

    /// Mirrors `SymbolEngine::decode(const void* addr, ..., bool do_demangle)`.
    /// Returns `Some((symbol_name, offset))` on success.
    pub fn decode(addr: *const c_void, do_demangle: bool) -> Option<(String, usize)> {
        if addr.is_null() || !ensure_initialized() {
            return None;
        }
        const MAX_SYM_NAME: usize = 512;
        let buf_size = std::mem::size_of::<ImagehlpSymbol64>() + MAX_SYM_NAME;
        let mut raw = vec![0u8; buf_size];
        let sym_ptr = raw.as_mut_ptr() as *mut ImagehlpSymbol64;
        unsafe {
            (*sym_ptr).size_of_struct = std::mem::size_of::<ImagehlpSymbol64>() as u32;
            (*sym_ptr).max_name_length = MAX_SYM_NAME as u32;
        }
        let mut disp: u64 = 0;
        let ok = unsafe {
            WindowsDbgHelp::sym_get_sym_from_addr64(
                GetCurrentProcess(),
                addr as usize as u64,
                &mut disp,
                sym_ptr,
            )
        };
        if !ok {
            return None;
        }
        let name_ptr = unsafe { (*sym_ptr).name.as_ptr() as *const c_char };
        let raw_name = unsafe { CStr::from_ptr(name_ptr).to_string_lossy().into_owned() };
        let final_name = if do_demangle {
            Self::demangle(&raw_name).unwrap_or(raw_name)
        } else {
            raw_name
        };
        Some((final_name, disp as usize))
    }

    /// Mirrors `SymbolEngine::demangle(const char* symbol, ...)`.
    pub fn demangle(symbol: &str) -> Option<String> {
        WindowsDbgHelp::undecorate_symbol_name(symbol, UNDNAME_COMPLETE)
    }

    /// Mirrors `SymbolEngine::get_source_info(const void* addr, ...)`.
    /// Returns `Some((filename, line_no))`.
    pub fn get_source_info(addr: *const c_void) -> Option<(String, u32)> {
        if addr.is_null() || !ensure_initialized() {
            return None;
        }
        let (file, line, _) =
            WindowsDbgHelp::sym_get_line_from_addr64(unsafe { GetCurrentProcess() }, addr as usize as u64)?;
        Some((file, line))
    }

    /// Mirrors `SymbolEngine::recalc_search_path`.
    pub fn recalc_search_path() -> bool {
        ensure_initialized()
    }

    /// Mirrors `SymbolEngine::refreshModuleList()`.
    pub fn refresh_module_list() -> bool {
        if !ensure_initialized() {
            return false;
        }
        WindowsDbgHelp::sym_refresh_module_list(unsafe { GetCurrentProcess() })
    }

    /// Mirrors `SymbolEngine::print_state_on(outputStream*)`.
    pub fn state_string() -> String {
        let init = SYM_INITIALIZED.load(Ordering::Acquire);
        let search_path = if init {
            WindowsDbgHelp::sym_get_search_path(unsafe { GetCurrentProcess() })
                .unwrap_or_else(|| "<unavailable>".to_string())
        } else {
            "<not initialized>".to_string()
        };
        format!(
            "SymbolEngine: initialized={}, search_path={}",
            init, search_path
        )
    }
}

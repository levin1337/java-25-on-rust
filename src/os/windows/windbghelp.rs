//! Port of OpenJDK 25 HotSpot `os/windows/windbghelp.hpp` and `windbghelp.cpp`.
//!
//! Thread-safe dynamic loader and wrapper around Windows `dbghelp.dll`
//! (`SymSetOptions`, `SymGetOptions`, `SymInitialize`, `SymGetSymFromAddr64`,
//! `UnDecorateSymbolName`, `SymSetSearchPath`, `SymGetSearchPath`,
//! `SymGetLineFromAddr64`, `SymRefreshModuleList`, `MiniDumpWriteDump`).

use std::ffi::{CString, c_char, c_void};
use std::sync::{Mutex, OnceLock};

pub type Handle = *mut c_void;
pub type HModule = *mut c_void;

pub const SYMOPT_UNDNAME: u32 = 0x0000_0002;
pub const SYMOPT_DEFERRED_LOADS: u32 = 0x0000_0004;
pub const SYMOPT_LOAD_LINES: u32 = 0x0000_0010;
pub const UNDNAME_COMPLETE: u32 = 0x0000;
pub const UNDNAME_NAME_ONLY: u32 = 0x1000;

/// `IMAGEHLP_SYMBOL64` prefix (`imagehlp.h`).
#[repr(C)]
pub struct ImagehlpSymbol64 {
    pub size_of_struct: u32,
    pub address: u64,
    pub size: u32,
    pub flags: u32,
    pub max_name_length: u32,
    pub name: [c_char; 1],
}

/// `IMAGEHLP_LINE64` (`imagehlp.h`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImagehlpLine64 {
    pub size_of_struct: u32,
    pub key: *mut c_void,
    pub line_number: u32,
    pub file_name: *mut c_char,
    pub address: u64,
}

impl Default for ImagehlpLine64 {
    fn default() -> Self {
        Self {
            size_of_struct: std::mem::size_of::<Self>() as u32,
            key: std::ptr::null_mut(),
            line_number: 0,
            file_name: std::ptr::null_mut(),
            address: 0,
        }
    }
}

type FnSymSetOptions = unsafe extern "system" fn(u32) -> u32;
type FnSymGetOptions = unsafe extern "system" fn() -> u32;
type FnSymInitialize = unsafe extern "system" fn(Handle, *const c_char, i32) -> i32;
type FnSymGetSymFromAddr64 =
    unsafe extern "system" fn(Handle, u64, *mut u64, *mut ImagehlpSymbol64) -> i32;
type FnUnDecorateSymbolName =
    unsafe extern "system" fn(*const c_char, *mut c_char, u32, u32) -> u32;
type FnSymSetSearchPath = unsafe extern "system" fn(Handle, *const c_char) -> i32;
type FnSymGetSearchPath = unsafe extern "system" fn(Handle, *mut c_char, i32) -> i32;
type FnSymGetLineFromAddr64 =
    unsafe extern "system" fn(Handle, u64, *mut u32, *mut ImagehlpLine64) -> i32;
type FnSymRefreshModuleList = unsafe extern "system" fn(Handle) -> i32;
type FnMiniDumpWriteDump = unsafe extern "system" fn(
    Handle,
    u32,
    Handle,
    u32,
    *mut c_void,
    *mut c_void,
    *mut c_void,
) -> i32;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(lp_lib_file_name: *const c_char) -> HModule;
    fn GetProcAddress(h_module: HModule, lp_proc_name: *const c_char) -> *const c_void;
    fn GetLastError() -> u32;
}

struct DbgHelpApi {
    module: HModule,
    load_error: u32,
    sym_set_options: Option<FnSymSetOptions>,
    sym_get_options: Option<FnSymGetOptions>,
    sym_initialize: Option<FnSymInitialize>,
    sym_get_sym_from_addr64: Option<FnSymGetSymFromAddr64>,
    undecorate_symbol_name: Option<FnUnDecorateSymbolName>,
    sym_set_search_path: Option<FnSymSetSearchPath>,
    sym_get_search_path: Option<FnSymGetSearchPath>,
    sym_get_line_from_addr64: Option<FnSymGetLineFromAddr64>,
    sym_refresh_module_list: Option<FnSymRefreshModuleList>,
    mini_dump_write_dump: Option<FnMiniDumpWriteDump>,
}

unsafe impl Send for DbgHelpApi {}
unsafe impl Sync for DbgHelpApi {}

static DBGHELP_LOCK: OnceLock<Mutex<DbgHelpApi>> = OnceLock::new();

unsafe fn load_sym<T: Copy>(module: HModule, name: &[u8]) -> Option<T> {
    if module.is_null() {
        return None;
    }
    let proc = unsafe { GetProcAddress(module, name.as_ptr() as *const c_char) };
    if proc.is_null() {
        None
    } else {
        Some(unsafe { std::mem::transmute_copy::<*const c_void, T>(&proc) })
    }
}

fn init_api() -> Mutex<DbgHelpApi> {
    let module = unsafe { LoadLibraryA(b"dbghelp.dll\0".as_ptr() as *const c_char) };
    let load_error = if module.is_null() {
        unsafe { GetLastError() }
    } else {
        0
    };
    let api = unsafe {
        DbgHelpApi {
            module,
            load_error,
            sym_set_options: load_sym(module, b"SymSetOptions\0"),
            sym_get_options: load_sym(module, b"SymGetOptions\0"),
            sym_initialize: load_sym(module, b"SymInitialize\0"),
            sym_get_sym_from_addr64: load_sym(module, b"SymGetSymFromAddr64\0"),
            undecorate_symbol_name: load_sym(module, b"UnDecorateSymbolName\0"),
            sym_set_search_path: load_sym(module, b"SymSetSearchPath\0"),
            sym_get_search_path: load_sym(module, b"SymGetSearchPath\0"),
            sym_get_line_from_addr64: load_sym(module, b"SymGetLineFromAddr64\0"),
            sym_refresh_module_list: load_sym(module, b"SymRefreshModuleList\0"),
            mini_dump_write_dump: load_sym(module, b"MiniDumpWriteDump\0"),
        }
    };
    Mutex::new(api)
}

fn api_lock() -> &'static Mutex<DbgHelpApi> {
    DBGHELP_LOCK.get_or_init(init_api)
}

/// Port of HotSpot `WindowsDbgHelp` namespace.
pub struct WindowsDbgHelp;

impl WindowsDbgHelp {
    pub fn pre_initialize() {
        let _ = api_lock();
    }

    pub fn sym_set_options(options: u32) -> u32 {
        let guard = api_lock().lock().unwrap();
        guard
            .sym_set_options
            .map(|f| unsafe { f(options) })
            .unwrap_or(0)
    }

    pub fn sym_get_options() -> u32 {
        let guard = api_lock().lock().unwrap();
        guard.sym_get_options.map(|f| unsafe { f() }).unwrap_or(0)
    }

    pub fn sym_initialize(
        h_process: Handle,
        user_search_path: Option<&str>,
        invade_process: bool,
    ) -> bool {
        let guard = api_lock().lock().unwrap();
        let Some(f) = guard.sym_initialize else {
            return false;
        };
        let c_path = user_search_path.and_then(|s| CString::new(s).ok());
        let ptr = c_path
            .as_ref()
            .map(|c| c.as_ptr())
            .unwrap_or(std::ptr::null());
        unsafe { f(h_process, ptr, if invade_process { 1 } else { 0 }) != 0 }
    }

    pub unsafe fn sym_get_sym_from_addr64(
        h_process: Handle,
        addr: u64,
        displacement: *mut u64,
        symbol: *mut ImagehlpSymbol64,
    ) -> bool {
        let guard = api_lock().lock().unwrap();
        let Some(f) = guard.sym_get_sym_from_addr64 else {
            return false;
        };
        unsafe { f(h_process, addr, displacement, symbol) != 0 }
    }

    pub fn undecorate_symbol_name(name: &str, flags: u32) -> Option<String> {
        let guard = api_lock().lock().unwrap();
        let f = guard.undecorate_symbol_name?;
        let c_name = CString::new(name).ok()?;
        let mut buf = vec![0u8; 1024];
        let len = unsafe {
            f(
                c_name.as_ptr(),
                buf.as_mut_ptr() as *mut c_char,
                buf.len() as u32,
                flags,
            )
        };
        if len == 0 {
            return None;
        }
        buf.truncate(len as usize);
        String::from_utf8(buf).ok()
    }

    pub fn sym_set_search_path(h_process: Handle, search_path: &str) -> bool {
        let guard = api_lock().lock().unwrap();
        let Some(f) = guard.sym_set_search_path else {
            return false;
        };
        let Ok(c_path) = CString::new(search_path) else {
            return false;
        };
        unsafe { f(h_process, c_path.as_ptr()) != 0 }
    }

    pub fn sym_get_search_path(h_process: Handle) -> Option<String> {
        let guard = api_lock().lock().unwrap();
        let f = guard.sym_get_search_path?;
        let mut buf = vec![0u8; 4096];
        let ok = unsafe { f(h_process, buf.as_mut_ptr() as *mut c_char, buf.len() as i32) };
        if ok == 0 {
            return None;
        }
        let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        buf.truncate(end);
        String::from_utf8(buf).ok()
    }

    pub fn sym_get_line_from_addr64(
        h_process: Handle,
        addr: u64,
    ) -> Option<(String, u32, u32)> {
        let guard = api_lock().lock().unwrap();
        let f = guard.sym_get_line_from_addr64?;
        let mut line = ImagehlpLine64::default();
        let mut disp: u32 = 0;
        let ok = unsafe { f(h_process, addr, &mut disp, &mut line) };
        if ok == 0 || line.file_name.is_null() {
            return None;
        }
        let file = unsafe {
            std::ffi::CStr::from_ptr(line.file_name)
                .to_string_lossy()
                .into_owned()
        };
        Some((file, line.line_number, disp))
    }

    pub fn sym_refresh_module_list(h_process: Handle) -> bool {
        let guard = api_lock().lock().unwrap();
        guard
            .sym_refresh_module_list
            .map(|f| unsafe { f(h_process) != 0 })
            .unwrap_or(false)
    }

    pub unsafe fn mini_dump_write_dump(
        h_process: Handle,
        process_id: u32,
        h_file: Handle,
        dump_type: u32,
        exception_param: *mut c_void,
        user_stream_param: *mut c_void,
        callback_param: *mut c_void,
    ) -> bool {
        let guard = api_lock().lock().unwrap();
        let Some(f) = guard.mini_dump_write_dump else {
            return false;
        };
        unsafe {
            f(
                h_process,
                process_id,
                h_file,
                dump_type,
                exception_param,
                user_stream_param,
                callback_param,
            ) != 0
        }
    }

    pub fn state_string() -> String {
        let guard = api_lock().lock().unwrap();
        if guard.module.is_null() {
            format!("dbghelp: failed to load (error={})", guard.load_error)
        } else {
            "dbghelp: loaded successfully".to_string()
        }
    }
}

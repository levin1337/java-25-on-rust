//! Port of `awt_PrintDialog.cpp` + `awt_PrintControl.cpp` (OpenJDK 25):
//! `WPrintDialogPeer._show` — the Win32 print dialog with the full
//! AwtPrintControl attribute bridge (~30 Java callbacks on WPrinterJob).

#![cfg(windows)]

use crate::share::classfile::classLoader::ClassLoader;
use crate::share::interpreter::bytecodeInterpreter::{self, Value};
use crate::share::oops::instanceKlass::InstanceKlass;
use crate::share::oops::typeArrayOop::TypeArrayOop;
use crate::share::runtime::javaCalls::{JavaCallArguments, JavaCalls};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::io;
use std::sync::{Arc, Mutex};

// ---------------------------------------------------------------------------
// Win32 externs
// ---------------------------------------------------------------------------

unsafe extern "system" {
    // comdlg32
    fn PrintDlgW(pd: *mut PrintDlg) -> i32;
    // winspool
    fn OpenPrinterW(name: *const u16, handle: *mut *mut c_void, defaults: *const c_void) -> i32;
    fn GetPrinterW(handle: *mut c_void, level: u32, buf: *mut u8, size: u32, needed: *mut u32) -> i32;
    fn ClosePrinter(handle: *mut c_void) -> i32;
    fn EnumPrintersW(flags: u32, name: *const u16, level: u32, buf: *mut u8, size: u32,
                     returned: *mut u32, count: *mut u32) -> i32;
    fn DocumentPropertiesW(hwnd: *mut c_void, hprinter: *mut c_void, name: *const u16,
                           devmode: *mut u8, devmode_in: *const u8, mode: u32) -> i32;
    fn DeviceCapabilitiesW(printer: *const u16, port: *const u16, capability: i32,
                           output: *mut u16, devmode: *const u8) -> i32;
    // kernel32 global memory
    fn GlobalAlloc(flags: u32, size: usize) -> *mut c_void;
    fn GlobalLock(h: *mut c_void) -> *mut c_void;
    fn GlobalUnlock(h: *mut c_void) -> i32;
    fn GlobalFree(h: *mut c_void) -> *mut c_void;
    fn GlobalSize(h: *mut c_void) -> usize;
    // user32
    fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
    fn IsWindow(hwnd: *mut c_void) -> i32;
    fn SetPropW(hwnd: *mut c_void, prop: *const u16, data: *mut c_void) -> *mut c_void;
    fn GetPropW(hwnd: *mut c_void, prop: *const u16) -> *mut c_void;
    fn RemovePropW(hwnd: *mut c_void, prop: *const u16) -> *mut c_void;
    fn SetWindowLongPtrW(hwnd: *mut c_void, index: i32, new: isize) -> isize;
    fn GetWindowLongPtrW(hwnd: *mut c_void, index: i32) -> isize;
    fn CallWindowProcW(prev: usize, hwnd: *mut c_void, msg: u32, w: usize, l: isize) -> isize;
    fn GetClassLongW(hwnd: *mut c_void, index: i32) -> usize;
    fn SetClassLongW(hwnd: *mut c_void, index: i32, value: usize) -> usize;
    fn SendMessageW(hwnd: *mut c_void, msg: u32, w: usize, l: isize) -> isize;
    fn CreateWindowExW(exstyle: u32, class: *const u16, title: *const u16, style: u32,
                       x: i32, y: i32, w: i32, h: i32, parent: *mut c_void,
                       menu: *mut c_void, inst: *mut c_void, param: *mut c_void) -> *mut c_void;
    fn GetSystemMetrics(index: i32) -> i32;
    fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
    fn SetFocus(hwnd: *mut c_void) -> *mut c_void;
    // gdi32
    fn GetDeviceCaps(hdc: *mut c_void, index: i32) -> i32;
    fn DeleteDC(hdc: *mut c_void) -> i32;
    #[link_name = "ResetDCW"]
    fn ResetDC(hdc: *mut c_void, devmode: *const u8) -> *mut c_void;
}

// ---- commdlg32 constants ----
const PD_ALLPAGES: u32 = 0x0000;
const PD_SELECTION: u32 = 0x0001;
const PD_PAGENUMS: u32 = 0x0002;
const PD_NOSELECTION: u32 = 0x0004;
const PD_NOPAGENUMS: u32 = 0x0008;
const PD_COLLATE: u32 = 0x0010;
const PD_PRINTTOFILE: u32 = 0x0020;
const PD_RETURNDC: u32 = 0x0100;
const PD_RETURNIC: u32 = 0x0200;
const PD_RETURNDEFAULT: u32 = 0x0400;
const PD_ENABLEPRINTHOOK: u32 = 0x1000;
const PD_ENABLESETUPHOOK: u32 = 0x2000;
const PD_USEDEVMODECOPIESANDCOLLATE: u32 = 0x40000;

// DEVMODE field bits / values
const DM_ORIENTATION: u32 = 0x0001;
const DM_PAPERSIZE: u32 = 0x0002;
const DM_COPIES: u32 = 0x0100;
const DM_DEFAULTSOURCE: u32 = 0x0200;
const DM_PRINTQUALITY: u32 = 0x0400;
const DM_COLOR: u32 = 0x0800;
const DM_DUPLEX: u32 = 0x1000;
const DM_YRESOLUTION: u32 = 0x2000;
const DM_COLLATE: u32 = 0x8000;
const DMORIENT_PORTRAIT: u16 = 1;
const DMORIENT_LANDSCAPE: u16 = 2;
const DMCOLLATE_FALSE: u16 = 0;
const DMCOLLATE_TRUE: u16 = 1;
const DMCOLOR_MONOCHROME: u16 = 1;
const DMCOLOR_COLOR: u16 = 2;
const DMDUP_SIMPLEX: u16 = 1;
const DMDUP_VERTICAL: u16 = 2;
const DMDUP_HORIZONTAL: u16 = 3;
const DMRES_DRAFT: i16 = -1;
const DMRES_LOW: i16 = -2;
const DMRES_MEDIUM: i16 = -3;
const DMRES_HIGH: i16 = -4;

// JDK UpdateAttributes dmValues bits (must match WPrinterJob.java)
const SET_COLOR: u32 = 0x00000200;
const SET_ORIENTATION: u32 = 0x00004000;
const SET_DUP_VERTICAL: u32 = 0x00000010;
const SET_DUP_HORIZONTAL: u32 = 0x00000020;
const SET_RES_HIGH: u32 = 0x00000040;
const SET_RES_LOW: u32 = 0x00000080;

const GHND: u32 = 0x0042; // GMEM_MOVEABLE | GMEM_ZEROINIT
const PRINTER_ENUM_LOCAL: u32 = 0x00000002;
const PRINTER_ENUM_CONNECTIONS: u32 = 0x00000004;
const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
const CS_SAVEBITS: usize = 0x02000000;
const GCL_STYLE: i32 = -26;
const GWLP_WNDPROC: i32 = -4;
const WM_INITDIALOG: u32 = 0x0110;
const WM_DESTROY: u32 = 0x0002;
const WM_COMMAND: u32 = 0x0111;
const WM_SETICON: u32 = 0x0080;
const ICON_BIG: usize = 1;
const IDOK: i32 = 1;
const IDCANCEL: usize = 2;

// DEVMODE offsets (bytes) — packed 2-byte alignment, sizeof(DEVMODE)=220
const OFF_DM_SIZE: usize = 68;
const OFF_DM_DRIVER_EXTRA: usize = 70;
const OFF_DM_FIELDS: usize = 72;
const OFF_DM_ORIENTATION: usize = 76;
const OFF_DM_PAPER_SIZE: usize = 78;
const OFF_DM_PAPER_LENGTH: usize = 80;
const OFF_DM_PAPER_WIDTH: usize = 82;
const OFF_DM_COPIES: usize = 86;
const OFF_DM_DEFAULT_SOURCE: usize = 88;
const OFF_DM_PRINT_QUALITY: usize = 90;
const OFF_DM_COLOR: usize = 92;
const OFF_DM_DUPLEX: usize = 94;
const OFF_DM_Y_RESOLUTION: usize = 96;
const OFF_DM_COLLATE: usize = 100;

// ---------------------------------------------------------------------------
// Structs
// ---------------------------------------------------------------------------

#[repr(C)]
struct PrintDlg {
    l_struct_size: u32,
    _pad0: u32,
    hwnd_owner: *mut c_void,
    h_dev_mode: *mut c_void,
    h_dev_names: *mut c_void,
    h_dc: *mut c_void,
    flags: u32,
    n_from_page: u16,
    n_to_page: u16,
    n_min_page: u16,
    n_max_page: u16,
    n_copies: u16,
    _pad1: u16,
    h_instance: *mut c_void,
    l_cust_data: isize,
    lpfn_print_hook: usize,
    lpfn_setup_hook: usize,
    lp_print_template_name: *const u16,
    lp_setup_template_name: *const u16,
    h_print_template: *mut c_void,
    h_setup_template: *mut c_void,
}

impl PrintDlg {
    fn new() -> Self {
        Self {
            l_struct_size: std::mem::size_of::<Self>() as u32,
            _pad0: 0,
            hwnd_owner: std::ptr::null_mut(),
            h_dev_mode: std::ptr::null_mut(),
            h_dev_names: std::ptr::null_mut(),
            h_dc: std::ptr::null_mut(),
            flags: 0,
            n_from_page: 1,
            n_to_page: 1,
            n_min_page: 1,
            n_max_page: 1,
            n_copies: 1,
            _pad1: 0,
            h_instance: std::ptr::null_mut(),
            l_cust_data: 0,
            lpfn_print_hook: 0,
            lpfn_setup_hook: 0,
            lp_print_template_name: std::ptr::null(),
            lp_setup_template_name: std::ptr::null(),
            h_print_template: std::ptr::null_mut(),
            h_setup_template: std::ptr::null_mut(),
        }
    }
}

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn obj_klass<'a>(
    loader: &ClassLoader<'a>,
    h: usize,
) -> Option<Arc<InstanceKlass<'a>>> {
    loader.borrow_objects().get(h).map(|o| o.klass.clone())
}

fn read_obj_field(
    loader: &ClassLoader,
    handle: usize,
    name: &[u8],
    desc: &[u8],
) -> Option<usize> {
    let objects = loader.borrow_objects();
    let object = objects.get(handle)?;
    let slot = object.klass.instanceField(name, desc).ok()? as usize;
    match object.fields.get(slot) {
        Some(Value::Object(h)) => Some(*h),
        _ => None,
    }
}

fn read_i64_field(loader: &ClassLoader, handle: usize, name: &[u8], desc: &[u8]) -> i64 {
    let objects = loader.borrow_objects();
    let Some(object) = objects.get(handle) else { return 0 };
    let Ok(slot) = object.klass.instanceField(name, desc) else { return 0 };
    match object.fields.get(slot as usize) {
        Some(Value::Long(v)) => *v,
        Some(Value::Int(v)) => i64::from(*v),
        _ => 0,
    }
}

/// Call a (private) instance method on `control` (WPrinterJob) via invokespecial.
fn call_job<'a>(
    loader: &ClassLoader<'a>,
    control: Value<'a>,
    control_klass: &Arc<InstanceKlass<'a>>,
    name: &[u8],
    desc: &[u8],
    args: &[Value<'a>],
    output: &mut dyn io::Write,
) -> io::Result<Option<Value<'a>>> {
    let mut call = JavaCallArguments::with_receiver(control);
    for a in args {
        call.push_oop(*a);
    }
    JavaCalls::call_special(loader, control_klass, name, desc, &call, output)
}

fn job_i32<'a>(
    loader: &ClassLoader<'a>,
    control: Value<'a>,
    klass: &Arc<InstanceKlass<'a>>,
    name: &[u8],
    output: &mut dyn io::Write,
) -> io::Result<i32> {
    let r = call_job(loader, control, klass, name, b"()I", &[], output)?;
    Ok(match r {
        Some(Value::Int(v)) => v,
        Some(Value::Long(v)) => v as i32,
        _ => 0,
    })
}

fn job_i64<'a>(
    loader: &ClassLoader<'a>,
    control: Value<'a>,
    klass: &Arc<InstanceKlass<'a>>,
    name: &[u8],
    output: &mut dyn io::Write,
) -> io::Result<i64> {
    let r = call_job(loader, control, klass, name, b"()J", &[], output)?;
    Ok(match r {
        Some(Value::Long(v)) => v,
        Some(Value::Int(v)) => i64::from(v),
        _ => 0,
    })
}

fn job_bool<'a>(
    loader: &ClassLoader<'a>,
    control: Value<'a>,
    klass: &Arc<InstanceKlass<'a>>,
    name: &[u8],
    output: &mut dyn io::Write,
) -> io::Result<bool> {
    let r = call_job(loader, control, klass, name, b"()Z", &[], output)?;
    Ok(matches!(r, Some(Value::Int(v)) if v != 0) || matches!(r, Some(Value::Long(v)) if v != 0))
}

fn job_string<'a>(
    loader: &ClassLoader<'a>,
    control: Value<'a>,
    klass: &Arc<InstanceKlass<'a>>,
    name: &[u8],
    output: &mut dyn io::Write,
) -> io::Result<Option<String>> {
    let r = call_job(loader, control, klass, name, b"()Ljava/lang/String;", &[], output)?;
    match r {
        Some(v) => super::stringNatives::string(loader, v).map(|c| c.map(|s| s.into_owned())),
        None => Ok(None),
    }
}

fn job_int_array<'a>(
    loader: &ClassLoader<'a>,
    control: Value<'a>,
    klass: &Arc<InstanceKlass<'a>>,
    output: &mut dyn io::Write,
) -> io::Result<Vec<i32>> {
    let r = call_job(loader, control, klass, b"getWin32MediaAttrib", b"()[I", &[], output)?;
    if let Some(Value::PrimitiveArray(h)) = r {
        let arrays = loader.arrays.borrow();
        if let Some(TypeArrayOop::Int(v)) = arrays.get(h) {
            return Ok(v.clone());
        }
    }
    Ok(Vec::new())
}

fn job_void<'a>(
    loader: &ClassLoader<'a>,
    control: Value<'a>,
    klass: &Arc<InstanceKlass<'a>>,
    name: &[u8],
    desc: &[u8],
    args: &[Value<'a>],
    output: &mut dyn io::Write,
) -> io::Result<()> {
    call_job(loader, control, klass, name, desc, args, output)?;
    Ok(())
}

fn set_bool_field(loader: &ClassLoader, handle: usize, name: &[u8], v: bool) {
    let _ = super::nativeLookup::set_instance_field(
        loader,
        handle,
        name,
        b"Z",
        Value::Int(v as i32),
    );
}

// ---------------------------------------------------------------------------
// Global-memory helpers (HGLOBAL = *mut c_void)
// ---------------------------------------------------------------------------

fn global_alloc(size: usize) -> *mut c_void {
    unsafe { GlobalAlloc(GHND, size) }
}

fn global_lock(h: *mut c_void) -> *mut c_void {
    unsafe { GlobalLock(h) }
}

fn global_unlock(h: *mut c_void) {
    unsafe { GlobalUnlock(h) };
}

fn global_free(h: *mut c_void) {
    unsafe { GlobalFree(h) };
}

/// Read/write helpers over a locked DEVMODE/DEVNAMES buffer.
fn dm_u16(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}
fn dm_u32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}
fn dm_set_u16(buf: &mut [u8], off: usize, v: u16) {
    buf[off..off + 2].copy_from_slice(&v.to_le_bytes());
}
fn dm_set_u32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}
fn dm_or_fields(buf: &mut [u8], bits: u32) {
    let f = dm_u32(buf, OFF_DM_FIELDS);
    dm_set_u32(buf, OFF_DM_FIELDS, f | bits);
}

// ---------------------------------------------------------------------------
// FindPrinter / IsSupportedLevel / CreateDevModeAndDevNames
// (ports of AwtPrintControl.cpp)
// ---------------------------------------------------------------------------

fn is_supported_level(hprinter: *mut c_void, level: u32) -> bool {
    unsafe {
        let mut needed: u32 = 0;
        if GetPrinterW(hprinter, level, std::ptr::null_mut(), 0, &mut needed) == 0
            && needed > 0
        {
            let mut buf = vec![0u8; needed as usize];
            if GetPrinterW(hprinter, level, buf.as_mut_ptr(), needed, &mut needed) != 0 {
                return true;
            }
        }
        false
    }
}

/// Reads a WCHAR string pointed to by an absolute pointer inside `buf`.
fn buf_wstr(buf: &[u8], ptr: usize, buf_base: usize) -> Option<String> {
    if ptr == 0 || ptr < buf_base || ptr >= buf_base + buf.len() {
        return None;
    }
    let off = ptr - buf_base;
    let mut chars = Vec::new();
    let mut i = off;
    while i + 1 < buf.len() {
        let c = u16::from_le_bytes([buf[i], buf[i + 1]]);
        if c == 0 { break; }
        chars.push(c);
        i += 2;
    }
    Some(String::from_utf16_lossy(&chars))
}

fn first_port(port: &str) -> String {
    port.split(',').next().unwrap_or("").trim().to_string()
}

/// PRINTER_INFO_4 entry offsets (x64): pPrinterName@0, pServerName@8, Attributes@16
/// PRINTER_INFO_5 entry offsets (x64): pServerName@0, pPrinterName@8, pPortName@16,
///   pDriverName@24, pComment@32, pLocation@40, pSecurityDescriptor@48,
///   Attributes@56, Priority@60, DefaultPriority@64, StartTime@68, UntilTime@72,
///   Status@76, cJobs@80, AveragePPM@84 → sizeof = 88
const INFO5_SIZE: usize = 88;
const INFO4_SIZE: usize = 24;
const INFO2_SIZE: usize = 148;

/// FindPrinter — searches EnumPrinters level-4 (names) then level-5 (ports).
/// Returns (printer_name, port_name).
fn find_printer(printer_name: Option<&str>) -> Option<(String, String)> {
    let name = printer_name?;
    unsafe {
        // Size probe: level 2 + level 5, take the larger.
        let mut returned: u32 = 0;
        let mut cb2: u32 = 0;
        let mut cb5: u32 = 0;
        EnumPrintersW(PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS, std::ptr::null(), 2,
                      std::ptr::null_mut(), 0, &mut cb2, &mut returned);
        EnumPrintersW(PRINTER_ENUM_LOCAL, std::ptr::null(), 5,
                      std::ptr::null_mut(), 0, &mut cb5, &mut returned);
        let cb = cb2.max(cb5);
        if cb == 0 { return None; }

        // Pass 1: name match over PRINTER_INFO_4 (local+connections).
        let mut buf = vec![0u8; cb as usize];
        let mut count: u32 = 0;
        if EnumPrintersW(PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS, std::ptr::null(), 4,
                         buf.as_mut_ptr(), cb, &mut cb2, &mut count) != 0
        {
            let base = buf.as_ptr() as usize;
            for i in 0..count as usize {
                let e = i * INFO4_SIZE;
                if e + 8 > buf.len() { break; }
                let pname_ptr = u64::from_le_bytes(buf[e..e + 8].try_into().unwrap()) as usize;
                let Some(pname) = buf_wstr(&buf, pname_ptr, base) else { continue };
                if pname.eq_ignore_ascii_case(name) {
                    return printer_name_and_port(&pname, None);
                }
            }
        }

        // Pass 2: PRINTER_INFO_5 — match printer name or any port in list.
        if EnumPrintersW(PRINTER_ENUM_LOCAL, std::ptr::null(), 5,
                         buf.as_mut_ptr(), cb, &mut cb5, &mut count) != 0
        {
            let base = buf.as_ptr() as usize;
            for i in 0..count as usize {
                let e = i * INFO5_SIZE;
                if e + 88 > buf.len() { break; }
                let pname_ptr = u64::from_le_bytes(buf[e + 8..e + 16].try_into().unwrap()) as usize;
                let port_ptr = u64::from_le_bytes(buf[e + 16..e + 24].try_into().unwrap()) as usize;
                let Some(pname) = buf_wstr(&buf, pname_ptr, base) else { continue };
                let ports = buf_wstr(&buf, port_ptr, base).unwrap_or_default();
                if pname.eq_ignore_ascii_case(name) {
                    let port = first_port(&ports);
                    if !port.is_empty() { return Some((pname, port)); }
                    return printer_name_and_port(&pname, None);
                }
                for port in ports.split(',') {
                    if port.trim().eq_ignore_ascii_case(name) {
                        return Some((pname.clone(), port.trim().to_string()));
                    }
                }
            }
        }
        None
    }
}

/// OpenPrinter + GetPrinter(5 or 2) → (printer_name, first_port).
fn printer_name_and_port(printer_name: &str, _unused: Option<()>) -> Option<(String, String)> {
    unsafe {
        let wname = wide(printer_name);
        let mut hp: *mut c_void = std::ptr::null_mut();
        if OpenPrinterW(wname.as_ptr(), &mut hp, std::ptr::null()) == 0 || hp.is_null() {
            return None;
        }
        let result = (|| {
            let mut needed: u32 = 0;
            GetPrinterW(hp, 5, std::ptr::null_mut(), 0, &mut needed);
            let mut buf = vec![0u8; needed.max(1024) as usize];
            let mut level = 5u32;
            if GetPrinterW(hp, level, buf.as_mut_ptr(), needed, &mut needed) == 0
                || !is_supported_level(hp, 5)
            {
                level = 2;
                GetPrinterW(hp, level, std::ptr::null_mut(), 0, &mut needed);
                buf = vec![0u8; needed.max(1024) as usize];
                if GetPrinterW(hp, 2, buf.as_mut_ptr(), needed, &mut needed) == 0 {
                    return (printer_name.to_string(), String::new());
                }
            }
            let base = buf.as_ptr() as usize;
            let (pname_off, port_off) = if level == 5 { (8usize, 16usize) } else { (8usize, 24usize) };
            let pname = if pname_off + 8 <= buf.len() {
                let p = u64::from_le_bytes(buf[pname_off..pname_off + 8].try_into().unwrap()) as usize;
                buf_wstr(&buf, p, base)
            } else { None };
            let port = if port_off + 8 <= buf.len() {
                let p = u64::from_le_bytes(buf[port_off..port_off + 8].try_into().unwrap()) as usize;
                buf_wstr(&buf, p, base).map(|s| first_port(&s)).unwrap_or_default()
            } else { String::new() };
            (pname.unwrap_or_else(|| printer_name.to_string()), port)
        })();
        ClosePrinter(hp);
        Some(result)
    }
}

/// CreateDevModeAndDevNames — builds ppd.hDevMode / ppd.hDevNames.
fn create_devmode_devnames(ppd: &mut PrintDlg, printer_name: &str, port_name: &str) -> bool {
    unsafe {
        let wname = wide(printer_name);
        let mut hp: *mut c_void = std::ptr::null_mut();
        if OpenPrinterW(wname.as_ptr(), &mut hp, std::ptr::null()) == 0 || hp.is_null() {
            return false;
        }
        let mut needed: u32 = 0;
        GetPrinterW(hp, 2, std::ptr::null_mut(), 0, &mut needed);
        if needed == 0 {
            ClosePrinter(hp);
            return false;
        }
        let mut buf = vec![0u8; needed as usize];
        if GetPrinterW(hp, 2, buf.as_mut_ptr(), needed, &mut needed) == 0 {
            ClosePrinter(hp);
            return false;
        }
        ClosePrinter(hp);

        // PRINTER_INFO_2 offsets (x64): pPrinterName@8, pPortName@24,
        // pDriverName@32, pDevMode@56
        let base = buf.as_ptr() as usize;
        let devmode_ptr = u64::from_le_bytes(buf[56..64].try_into().unwrap()) as usize;
        let driver_ptr = u64::from_le_bytes(buf[32..40].try_into().unwrap()) as usize;
        let _port_ptr = u64::from_le_bytes(buf[24..32].try_into().unwrap()) as usize;

        // Copy DEVMODE (sizeof 220 + dmDriverExtra)
        if devmode_ptr != 0 && devmode_ptr >= base && devmode_ptr + 220 <= base + buf.len() {
            let off = devmode_ptr - base;
            let extra = dm_u16(&buf, off + OFF_DM_DRIVER_EXTRA) as usize;
            let size = 220 + extra;
            let h = GlobalAlloc(GHND, size);
            if h.is_null() {
                return false;
            }
            let dst = GlobalLock(h) as *mut u8;
            if dst.is_null() {
                GlobalFree(h);
                return false;
            }
            std::ptr::copy_nonoverlapping(buf.as_ptr().add(off), dst, size);
            GlobalUnlock(h);
            ppd.h_dev_mode = h;
        }

        // Build DEVNAMES: 3 WORD offsets + driver/printer/port WCHAR strings.
        let driver = buf_wstr(&buf, driver_ptr, base).unwrap_or_default();
        let port = if port_name.is_empty() {
            buf_wstr(&buf, _port_ptr, base).map(|s| first_port(&s)).unwrap_or_default()
        } else {
            first_port(port_name)
        };
        let driver_w = wide(&driver);
        let printer_w = wide(printer_name);
        let port_w = wide(&port);
        let total = 8 + (driver_w.len() + printer_w.len() + port_w.len()) * 2;
        let h = GlobalAlloc(GHND, total);
        if h.is_null() {
            return false;
        }
        let dst = GlobalLock(h) as *mut u8;
        if dst.is_null() {
            GlobalFree(h);
            return false;
        }
        unsafe {
            // DEVNAMES: 4-WORD header (offsets in WCHARs, strings at byte 8)
            *(dst as *mut u16) = 4; // wDriverOffset = sizeof(DEVNAMES)/2
            *(dst.add(2) as *mut u16) = 4 + driver_w.len() as u16;
            *(dst.add(4) as *mut u16) = 4 + driver_w.len() as u16 + printer_w.len() as u16;
            *(dst.add(6) as *mut u16) = 0; // wDefault
            let mut p = dst.add(8);
            for s in [&driver_w, &printer_w, &port_w] {
                for &c in s.iter() {
                    *(p as *mut u16) = c;
                    p = p.add(2);
                }
            }
        }
        GlobalUnlock(h);
        ppd.h_dev_names = h;
        true
    }
}

/// getNearestMatchingPaper — DeviceCapabilities DC_PAPERSIZE match.
/// Returns (paper_id, width_pts, height_pts).
fn nearest_matching_paper(printer: &str, port: &str, orig_wid: f64, orig_hgt: f64)
    -> (u16, f64, f64)
{
    const LOMETRIC_TO_POINTS: f64 = 72.0 / 254.0;
    const EPSILON: f64 = 0.50;
    const TOLERANCE: f64 = 72.0;
    unsafe {
        let pw = wide(printer);
        let pw_port = wide(port);
        // DC_PAPERSIZE = 3, DC_PAPERS = 2
        let num = DeviceCapabilitiesW(pw.as_ptr(), pw_port.as_ptr(), 3,
                                      std::ptr::null_mut(), std::ptr::null());
        if num <= 0 { return (0, 0.0, 0.0); }
        let n = num as usize;
        let mut papers = vec![0u16; n];
        let mut sizes = vec![0i32; n * 2]; // POINT {x,y}
        DeviceCapabilitiesW(pw.as_ptr(), pw_port.as_ptr(), 2,
                            papers.as_mut_ptr(), std::ptr::null());
        DeviceCapabilitiesW(pw.as_ptr(), pw_port.as_ptr(), 3,
                            sizes.as_mut_ptr() as *mut u16, std::ptr::null());

        let mut closest = (0u16, 0.0f64, 0.0f64);
        let mut least = orig_wid * orig_wid + orig_hgt * orig_hgt;
        for i in 0..n {
            let widpts = sizes[i * 2] as f64 * LOMETRIC_TO_POINTS;
            let hgtpts = sizes[i * 2 + 1] as f64 * LOMETRIC_TO_POINTS;
            if (orig_wid - widpts).abs() < EPSILON && (orig_hgt - hgtpts).abs() < EPSILON {
                return (papers[i], orig_wid, orig_hgt);
            }
            let dw = (widpts - orig_wid).abs();
            let dh = (hgtpts - orig_hgt).abs();
            let ls = dw * dw + dh * dh;
            if dw < TOLERANCE && dh < TOLERANCE && ls < least {
                least = ls;
                closest = (papers[i], widpts, hgtpts);
            }
        }
        closest
    }
}

// ---------------------------------------------------------------------------
// Java callback plumbing for WPrinterJob (AwtPrintControl)
// ---------------------------------------------------------------------------

struct JobCtx<'a> {
    control: Value<'a>,
    klass: Arc<InstanceKlass<'a>>,
    handle: usize,
}

fn get_job<'a>(
    loader: &ClassLoader<'a>,
    target: usize,
    output: &mut dyn io::Write,
) -> io::Result<Option<JobCtx<'a>>> {
    let Some(control) = read_obj_field(loader, target, b"pjob", b"Ljava/awt/print/PrinterJob;") else {
        return Ok(None);
    };
    let Some(klass) = obj_klass(loader, control) else { return Ok(None) };
    // Force class init like JNI FindClass would have ensured.
    bytecodeInterpreter::initialize(loader, &klass, output, 0)?;
    Ok(Some(JobCtx { control: Value::Object(control), klass, handle: control }))
}

// ---------------------------------------------------------------------------
// InitPrintDialog (port)
// ---------------------------------------------------------------------------

fn init_print_dialog<'a>(
    loader: &ClassLoader<'a>,
    job: &JobCtx<'a>,
    pd: &mut PrintDlg,
    output: &mut dyn io::Write,
) -> io::Result<bool> {
    // hwndOwner from dialogOwnerPeer field → peer pData
    if let Some(owner_peer) = read_obj_field(
        loader, job.handle, b"dialogOwnerPeer", b"Ljava/awt/peer/ComponentPeer;",
    ) {
        let hwnd = crate::share::prims::awtWinNatives::peer_hwnd_of(loader, owner_peer);
        if hwnd != 0 {
            pd.hwnd_owner = hwnd as *mut c_void;
        }
    }

    // printerName = getPrinterAttrib()
    let Some(printer_name) = job_string(
        loader, job.control, &job.klass, b"getPrinterAttrib", output,
    )? else {
        // No default printer → return TRUE so PrintDlg prompts to install one.
        return Ok(true);
    };
    if printer_name.is_empty() {
        return Ok(true);
    }

    pd.h_dev_mode = job_i64(loader, job.control, &job.klass, b"getDevMode", output)? as *mut c_void;
    pd.h_dev_names = job_i64(loader, job.control, &job.klass, b"getDevNames", output)? as *mut c_void;

    let mut print_name: Option<String> = None;
    let mut port_name: Option<String> = None;
    let mut same_printer = false;

    // If saved DEVNAMES names the same printer, reuse it.
    if !pd.h_dev_names.is_null() {
        unsafe {
            let h = global_lock(pd.h_dev_names);
            if !h.is_null() {
                let buf = std::slice::from_raw_parts(h as *const u8, GlobalSize(pd.h_dev_names));
                let dev_off = u16::from_le_bytes([buf[2], buf[3]]) as usize;
                let out_off = u16::from_le_bytes([buf[4], buf[5]]) as usize;
                let base = buf.as_ptr() as usize;
                let dev = buf_wstr(buf, base + dev_off * 2, base).unwrap_or_default();
                let outp = buf_wstr(buf, base + out_off * 2, base).unwrap_or_default();
                if dev == printer_name {
                    same_printer = true;
                    print_name = Some(dev);
                    port_name = Some(outp);
                }
                global_unlock(pd.h_dev_names);
            }
        }
    }

    if !same_printer {
        let found = find_printer(Some(&printer_name));
        let Some((found_printer, found_port)) = found else {
            return Ok(false);
        };
        if !create_devmode_devnames(pd, &found_printer, &found_port) {
            return Ok(false);
        }
        print_name = Some(found_printer);
        port_name = Some(found_port);
    }
    let print_name = print_name.unwrap_or_default();
    let port_name = port_name.unwrap_or_default();

    // PrintDlg may replace the handles; clear our saved copies.
    job_void(loader, job.control, &job.klass, b"setDevMode",
             b"(J)V", &[Value::Long(0)], output)?;
    job_void(loader, job.control, &job.klass, b"setDevNames",
             b"(J)V", &[Value::Long(0)], output)?;

    // ---- Fill PRINTDLG from attributes ----
    pd.flags = PD_ENABLEPRINTHOOK | PD_RETURNDC | PD_USEDEVMODECOPIESANDCOLLATE;
    pd.lpfn_print_hook = print_dialog_hook as usize;
    pd.lpfn_setup_hook = print_dialog_hook as usize;

    let from = job_i32(loader, job.control, &job.klass, b"getFromPageAttrib", output)? as u16;
    let to = job_i32(loader, job.control, &job.klass, b"getToPageAttrib", output)? as u16;
    let min = job_i32(loader, job.control, &job.klass, b"getMinPageAttrib", output)? as u16;
    let max_i = job_i32(loader, job.control, &job.klass, b"getMaxPageAttrib", output)?;
    let select = job_i32(loader, job.control, &job.klass, b"getSelectAttrib", output)? as u32;

    pd.n_from_page = from;
    pd.n_to_page = to;
    pd.n_min_page = min;
    pd.n_max_page = if max_i <= u16::MAX as i32 { max_i as u16 } else { u16::MAX };
    if pd.n_min_page > pd.n_from_page { pd.n_min_page = pd.n_from_page; }
    if pd.n_max_page < pd.n_to_page { pd.n_max_page = pd.n_to_page; }
    if select != 0 && (u32::from(pd.n_from_page) > u32::from(pd.n_min_page)
        || u32::from(pd.n_to_page) < u32::from(pd.n_max_page))
    {
        if select == PD_SELECTION {
            pd.flags |= PD_SELECTION;
        } else {
            pd.flags |= PD_PAGENUMS;
        }
    }
    if job_bool(loader, job.control, &job.klass, b"getDestAttrib", output)? {
        pd.flags |= PD_PRINTTOFILE;
    }
    if select != 0 {
        pd.flags |= select;
    }

    // DEVMODE-driven attributes
    if !pd.h_dev_mode.is_null() {
        unsafe {
            let h = global_lock(pd.h_dev_mode);
            if h.is_null() {
                return Ok(false);
            }
            let size = 220 + dm_u16(std::slice::from_raw_parts(h as *const u8, 220), OFF_DM_DRIVER_EXTRA) as usize;
            let mut devmode = vec![0u8; size];
            std::ptr::copy_nonoverlapping(h as *const u8, devmode.as_mut_ptr(), size);

            let copies = job_i32(loader, job.control, &job.klass, b"getCopiesAttrib", output)?;
            if copies > 0 {
                dm_or_fields(&mut devmode, DM_COPIES);
                dm_set_u16(&mut devmode, OFF_DM_COPIES, copies as u16);
            }
            let orient = job_i32(loader, job.control, &job.klass, b"getOrientAttrib", output)?;
            if orient == 0 {
                dm_or_fields(&mut devmode, DM_ORIENTATION);
                dm_set_u16(&mut devmode, OFF_DM_ORIENTATION, DMORIENT_LANDSCAPE);
            } else if orient == 1 {
                dm_or_fields(&mut devmode, DM_ORIENTATION);
                dm_set_u16(&mut devmode, OFF_DM_ORIENTATION, DMORIENT_PORTRAIT);
            }
            let collate = job_i32(loader, job.control, &job.klass, b"getCollateAttrib", output)?;
            if collate == 1 {
                dm_or_fields(&mut devmode, DM_COLLATE);
                dm_set_u16(&mut devmode, OFF_DM_COLLATE, DMCOLLATE_TRUE);
            } else if collate == 0 {
                dm_or_fields(&mut devmode, DM_COLLATE);
                dm_set_u16(&mut devmode, OFF_DM_COLLATE, DMCOLLATE_FALSE);
            }
            let quality = job_i32(loader, job.control, &job.klass, b"getQualityAttrib", output)?;
            if quality != 0 {
                dm_or_fields(&mut devmode, DM_PRINTQUALITY);
                dm_set_u16(&mut devmode, OFF_DM_PRINT_QUALITY, quality as u16);
            }
            let color = job_i32(loader, job.control, &job.klass, b"getColorAttrib", output)?;
            if color != 0 {
                dm_or_fields(&mut devmode, DM_COLOR);
                dm_set_u16(&mut devmode, OFF_DM_COLOR, color as u16);
            }
            let sides = job_i32(loader, job.control, &job.klass, b"getSidesAttrib", output)?;
            if sides != 0 {
                dm_or_fields(&mut devmode, DM_DUPLEX);
                dm_set_u16(&mut devmode, OFF_DM_DUPLEX, sides as u16);
            }
            let media = job_int_array(loader, job.control, &job.klass, output)?;
            if media.len() >= 2 && media[0] != 0 && media[1] != 0 {
                dm_or_fields(&mut devmode, DM_PAPERSIZE);
                let (pid, _nw, _nh) = nearest_matching_paper(
                    &print_name, &port_name, media[0] as f64, media[1] as f64,
                );
                dm_set_u16(&mut devmode, OFF_DM_PAPER_SIZE, pid);
            }
            std::ptr::copy_nonoverlapping(devmode.as_ptr(), h as *mut u8, size);
            global_unlock(pd.h_dev_mode);
        }
    }
    Ok(true)
}

// ---------------------------------------------------------------------------
// UpdateAttributes (port)
// ---------------------------------------------------------------------------

fn update_attributes<'a>(
    loader: &ClassLoader<'a>,
    job: &JobCtx<'a>,
    pd: &mut PrintDlg,
    output: &mut dyn io::Write,
) -> io::Result<()> {
    let mut pd_flags = pd.flags;
    let mut dm_fields: u32 = 0;
    let mut dm_values: u32 = 0;
    let mut copies: u32 = 1;

    // Refresh default PrintService printer name.
    let _ = job_string(loader, job.control, &job.klass, b"getPrinterAttrib", output)?;

    // DEVMODE → dmFields/dmValues/copies
    if !pd.h_dev_mode.is_null() {
        unsafe {
            let h = global_lock(pd.h_dev_mode);
            if !h.is_null() {
                let buf = std::slice::from_raw_parts(h as *const u8, 220);
                let fields = dm_u32(buf, OFF_DM_FIELDS);
                let copies_dm = dm_u16(buf, OFF_DM_COPIES);
                let orient = dm_u16(buf, OFF_DM_ORIENTATION);
                let collate_dm = dm_u16(buf, OFF_DM_COLLATE);
                let pq = dm_u16(buf, OFF_DM_PRINT_QUALITY);
                let yres = dm_u16(buf, OFF_DM_Y_RESOLUTION);
                let color_dm = dm_u16(buf, OFF_DM_COLOR);
                let duplex = dm_u16(buf, OFF_DM_DUPLEX);
                let paper_size = dm_u16(buf, OFF_DM_PAPER_SIZE);
                let paper_w = dm_u16(buf, OFF_DM_PAPER_WIDTH);
                let paper_l = dm_u16(buf, OFF_DM_PAPER_LENGTH);
                let default_src = dm_u16(buf, OFF_DM_DEFAULT_SOURCE);

                if fields & DM_COPIES != 0 {
                    dm_fields |= DM_COPIES;
                    copies = u32::from(copies_dm);
                    if pd.n_copies == 1 {
                        set_bool_field(loader, job.handle, b"driverDoesMultipleCopies", true);
                    } else {
                        copies = u32::from(pd.n_copies);
                    }
                }
                if fields & DM_PAPERSIZE != 0 {
                    job_void(loader, job.control, &job.klass, b"setWin32MediaAttrib",
                             b"(III)V", &[Value::Int(paper_size as i32),
                                          Value::Int(paper_w as i32),
                                          Value::Int(paper_l as i32)], output)?;
                }
                if fields & DM_DEFAULTSOURCE != 0 {
                    job_void(loader, job.control, &job.klass, b"setMediaTrayAttrib",
                             b"(I)V", &[Value::Int(default_src as i32)], output)?;
                }
                if fields & DM_COLOR != 0 {
                    dm_fields |= DM_COLOR;
                    if color_dm == DMCOLOR_COLOR { dm_values |= SET_COLOR; }
                }
                if fields & DM_ORIENTATION != 0 {
                    dm_fields |= DM_ORIENTATION;
                    if orient == DMORIENT_LANDSCAPE { dm_values |= SET_ORIENTATION; }
                }
                if fields & DM_COLLATE != 0 {
                    dm_fields |= DM_COLLATE;
                    if collate_dm == DMCOLLATE_TRUE {
                        pd_flags |= PD_COLLATE;
                        set_bool_field(loader, job.handle, b"driverDoesCollation", true);
                    } else {
                        pd_flags &= !PD_COLLATE;
                    }
                }
                if fields & DM_PRINTQUALITY != 0 {
                    let pq_i = pq as i16;
                    if pq_i < 0 {
                        dm_fields |= DM_PRINTQUALITY;
                        if pq_i == DMRES_HIGH {
                            dm_values |= SET_RES_HIGH;
                        } else if pq_i == DMRES_LOW || pq_i == DMRES_DRAFT {
                            dm_values |= SET_RES_LOW;
                        }
                    } else {
                        let x_res = pq_i;
                        let y_res = if fields & DM_YRESOLUTION != 0 && yres > 10 {
                            yres as i16
                        } else {
                            pq_i
                        };
                        job_void(loader, job.control, &job.klass, b"setResolutionDPI",
                                 b"(II)V", &[Value::Int(x_res as i32), Value::Int(y_res as i32)],
                                 output)?;
                    }
                }
                if fields & DM_DUPLEX != 0 {
                    dm_fields |= DM_DUPLEX;
                    if duplex == DMDUP_HORIZONTAL {
                        dm_values |= SET_DUP_HORIZONTAL;
                    } else if duplex == DMDUP_VERTICAL {
                        dm_values |= SET_DUP_VERTICAL;
                    }
                }
                global_unlock(pd.h_dev_mode);
            }
        }
    } else {
        copies = u32::from(pd.n_copies);
    }

    // DEVNAMES → printer name + FILE: detection
    if !pd.h_dev_names.is_null() {
        unsafe {
            let h = global_lock(pd.h_dev_names);
            if !h.is_null() {
                let buf = std::slice::from_raw_parts(h as *const u8, GlobalSize(pd.h_dev_names));
                let dev_off = u16::from_le_bytes([buf[2], buf[3]]) as usize;
                let out_off = u16::from_le_bytes([buf[4], buf[5]]) as usize;
                let base = buf.as_ptr() as usize;
                if let Some(dev) = buf_wstr(buf, base + dev_off * 2, base) {
                    let sv = Value::HostString(loader.storage.alloc_str(&dev));
                    job_void(loader, job.control, &job.klass, b"setPrinterNameAttrib",
                             b"(Ljava/lang/String;)V", &[sv], output)?;
                }
                if let Some(outp) = buf_wstr(buf, base + out_off * 2, base) {
                    if outp == "FILE:" {
                        pd_flags |= PD_PRINTTOFILE;
                    }
                }
                global_unlock(pd.h_dev_names);
            }
        }
    }

    job_void(loader, job.control, &job.klass, b"setNativeAttributes",
             b"(III)V", &[Value::Int(pd_flags as i32), Value::Int(dm_fields as i32),
                          Value::Int(dm_values as i32)], output)?;
    job_void(loader, job.control, &job.klass, b"setRangeCopiesAttribute",
             b"(IIZI)V", &[Value::Int(i32::from(pd.n_from_page)),
                          Value::Int(i32::from(pd.n_to_page)),
                          Value::Int(((pd_flags & PD_PAGENUMS) != 0) as i32),
                          Value::Int(copies as i32)], output)?;

    // HDC swap
    let old_dc = job_i64(loader, job.control, &job.klass, b"getPrintDC", output)?;
    let new_dc = pd.h_dc as i64;
    if new_dc != old_dc {
        if old_dc != 0 {
            unsafe { DeleteDC(old_dc as *mut c_void) };
        }
        job_void(loader, job.control, &job.klass, b"setPrintDC",
                 b"(J)V", &[Value::Long(new_dc)], output)?;
    }
    // setCapabilities(env, printCtrl, pd.hDC) — refresh printer caps on new DC.
    set_capabilities(loader, job, pd.h_dc as isize, output)?;

    // HGLOBAL swaps
    let old_g = job_i64(loader, job.control, &job.klass, b"getDevMode", output)?;
    if pd.h_dev_mode as i64 != old_g {
        job_void(loader, job.control, &job.klass, b"setDevMode",
                 b"(J)V", &[Value::Long(pd.h_dev_mode as i64)], output)?;
    }
    let old_g = job_i64(loader, job.control, &job.klass, b"getDevNames", output)?;
    if pd.h_dev_names as i64 != old_g {
        job_void(loader, job.control, &job.klass, b"setDevNames",
                 b"(J)V", &[Value::Long(pd.h_dev_names as i64)], output)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Dialog hooks (PrintDialogHookProc + subclassed wndproc)
// ---------------------------------------------------------------------------

struct PrintDlgCtx {
    peer: usize,
    loader: usize, // *const ClassLoader<'static> — valid for the modal call
}

thread_local! {
    static PRINT_CTX: RefCell<Option<PrintDlgCtx>> = const { RefCell::new(None) };
}

static OLD_WNDPROCS: Mutex<Option<HashMap<usize, usize>>> = Mutex::new(None);

fn set_ctx(peer: usize, loader: usize) {
    PRINT_CTX.with(|c| *c.borrow_mut() = Some(PrintDlgCtx { peer, loader }));
}
fn clear_ctx() {
    PRINT_CTX.with(|c| *c.borrow_mut() = None);
}

fn ctx() -> Option<PrintDlgCtx> {
    PRINT_CTX.with(|c| {
        c.borrow().as_ref().map(|x| PrintDlgCtx { peer: x.peer, loader: x.loader })
    })
}

/// peer.setHWnd(J)V — private synchronized method on the dialog peer.
fn peer_set_hwnd(peer: usize, loader_ptr: usize, hwnd: isize) {
    unsafe {
        let loader = &*(loader_ptr as *const ClassLoader<'static>);
        let Some(klass) = obj_klass(loader, peer) else { return };
        let mut sink = io::sink();
        let value = Value::Object(peer);
        let mut call = JavaCallArguments::with_receiver(value);
        call.push_long(hwnd as i64);
        let _ = JavaCalls::call_special(
            loader, &klass, b"setHWnd", b"(J)V", &call, &mut sink,
        );
    }
}

unsafe extern "system" fn print_dialog_wndproc(
    hwnd: *mut c_void, msg: u32, w: usize, l: isize,
) -> isize {
    if msg == WM_COMMAND && (w as u16 == IDOK as u16 || w as u16 == IDCANCEL as u16) {
        if let Some(c) = ctx() {
            peer_set_hwnd(c.peer, c.loader, 0);
        }
    }
    let key = hwnd as usize;
    let old = OLD_WNDPROCS.lock().unwrap().as_ref()
        .and_then(|m| m.get(&key).copied()).unwrap_or(0);
    if old != 0 {
        CallWindowProcW(old, hwnd, msg, w, l)
    } else {
        0
    }
}

/// PrintDialogHookProc — WM_INITDIALOG: setHWnd, SetProp, CS_SAVEBITS fix,
/// SetFocus, parentless icon, subclass wndproc.
unsafe extern "system" fn print_dialog_hook(
    hdlg: *mut c_void, msg: u32, _w: usize, l: isize,
) -> usize {
    if msg == WM_INITDIALOG {
        SetForegroundWindow(hdlg);
        // pd->lCustData = peer handle
        let peer = l as usize;
        if let Some(c) = ctx() {
            debug_assert_eq!(c.peer, peer);
            peer_set_hwnd(peer, c.loader, hdlg as isize);
        }
        // Store peer in a property for the wndproc path (JDK ModalDialogPeerProp).
        SetPropW(hdlg, wide_static("AwtPrintPeer").as_ptr(), peer as *mut c_void);
        // Disable CS_SAVEBITS
        let style = GetClassLongW(hdlg, GCL_STYLE);
        SetClassLongW(hdlg, GCL_STYLE, (style & !CS_SAVEBITS) as usize);
        SetFocus(hdlg);
        // Subclass
        let old = SetWindowLongPtrW(hdlg, GWLP_WNDPROC, print_dialog_wndproc as usize as isize);
        if old != 0 {
            OLD_WNDPROCS.lock().unwrap().get_or_insert_with(HashMap::new)
                .insert(hdlg as usize, old as usize);
        }
    } else if msg == WM_DESTROY {
        let old = OLD_WNDPROCS.lock().unwrap().as_ref()
            .and_then(|m| m.get(&(hdlg as usize)).copied());
        if let Some(old) = old {
            let _ = SetWindowLongPtrW(hdlg, GWLP_WNDPROC, old as isize);
            OLD_WNDPROCS.lock().unwrap().as_mut().unwrap().remove(&(hdlg as usize));
        }
        RemovePropW(hdlg, wide_static("AwtPrintPeer").as_ptr());
    }
    0
}

fn wide_static(s: &str) -> &'static [u16] {
    // Leak a NUL-terminated wide string — called rarely (dialog open/close).
    let v: &'static [u16] = Box::leak(
        s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>().into_boxed_slice(),
    );
    v
}

// ---------------------------------------------------------------------------
// Entry point: WPrintDialogPeer._show
// ---------------------------------------------------------------------------

/// Port of Java_sun_awt_windows_WPrintDialogPeer__1show.
/// `peer` is the WPrintDialogPeer object handle (arguments[0]).
pub(crate) fn show_print_dialog<'a>(
    loader: &ClassLoader<'a>,
    peer: usize,
    output: &mut dyn io::Write,
    _depth: usize,
) -> io::Result<bool> {
    // target = peer.target (java.awt.Dialog), parent = peer.parent (WComponentPeer),
    // control = target.pjob (PrinterJob).
    let Some(target) = read_obj_field(loader, peer, b"target", b"Ljava/awt/Component;") else {
        return Ok(false);
    };
    let parent = read_obj_field(loader, peer, b"parent", b"Lsun/awt/windows/WComponentPeer;");
    let Some(control) = read_obj_field(loader, target, b"pjob", b"Ljava/awt/print/PrinterJob;") else {
        return Ok(false);
    };
    let Some(klass) = obj_klass(loader, control) else { return Ok(false) };
    bytecodeInterpreter::initialize(loader, &klass, output, 0)?;
    let job = JobCtx {
        control: Value::Object(control),
        klass,
        handle: control,
    };

    let awt_parent_hwnd = parent
        .map(|p| crate::share::prims::awtWinNatives::peer_hwnd_of(loader, p))
        .unwrap_or(0);

    let mut pd = PrintDlg::new();
    pd.l_cust_data = peer as isize;

    let ok = init_print_dialog(loader, &job, &mut pd, output)?;
    let mut result = false;

    if !ok {
        // Couldn't use printer / spooler not running → Page dialog default path.
        pd.flags = PD_RETURNDEFAULT | PD_RETURNDC;
        pd.lpfn_print_hook = 0;
        unsafe {
            PrintDlgW(&mut pd);
        }
        result = false;
    } else {
        // hooks already set inside init (lpfnPrintHook/SetupHook + lCustData).
        // hwndOwner: parent window if valid, else toolkit hidden hwnd when
        // awtParent exists, else NULL.
        let parent_id = job_i64(loader, job.control, &job.klass, b"getParentWindowID", output)?;
        unsafe {
            if parent_id != 0 && IsWindow(parent_id as *mut c_void) != 0 {
                pd.hwnd_owner = parent_id as *mut c_void;
            } else if awt_parent_hwnd != 0 {
                pd.hwnd_owner = toolkit_hwnd() as *mut c_void;
            } else {
                pd.hwnd_owner = std::ptr::null_mut();
            }
        }

        set_ctx(peer, loader as *const _ as usize);
        let ret = unsafe { PrintDlgW(&mut pd) != 0 };
        clear_ctx();

        if ret {
            update_attributes(loader, &job, &mut pd, output)?;
            result = true;
        }
        // AwtDialog::ModalActivateNextWindow — our modality is Java-side.
    }
    Ok(result)
}

/// Hidden toolkit owner window (AwtToolkit::GetHWnd equivalent).
pub(crate) fn toolkit_hwnd() -> isize {
    static HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
    let h = HWND.load(std::sync::atomic::Ordering::Relaxed);
    if h != 0 { return h; }
    let cls = wide_static("JVM25AwtWindow");
    let title = wide_static("");
    let hwnd = unsafe {
        CreateWindowExW(0, cls.as_ptr(), title.as_ptr(), 0x00CF0000, // WS_OVERLAPPED
                        0, 0, 0, 0, std::ptr::null_mut(), std::ptr::null_mut(),
                        std::ptr::null_mut(), std::ptr::null_mut())
    } as isize;
    unsafe {
        ShowWindow(hwnd as *mut c_void, 0); // SW_HIDE
    }
    HWND.store(hwnd, std::sync::atomic::Ordering::Relaxed);
    hwnd
}

// ---------------------------------------------------------------------------
// setCapabilities (port of awt_PrintJob.cpp) — GetDeviceCaps → WPrinterJob
// int fields; forces DEVMODE orientation to portrait + ResetDC when the
// stored devmode says landscape (AWT does its own rotation).
// ---------------------------------------------------------------------------

const HORZRES: i32 = 8;
const VERTRES: i32 = 10;
const LOGPIXELSX: i32 = 88;
const LOGPIXELSY: i32 = 90;
const PHYSICALWIDTH: i32 = 110;
const PHYSICALHEIGHT: i32 = 111;
const PHYSICALOFFSETX: i32 = 112;
const PHYSICALOFFSETY: i32 = 113;

fn set_int_field(loader: &ClassLoader, handle: usize, name: &[u8], value: i32) -> io::Result<()> {
    super::nativeLookup::set_instance_field(loader, handle, name, b"I", Value::Int(value))
}

/// Orientation from the job's saved DEVMODE (getDevMode()J → GlobalLock).
fn devmode_orientation<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>, output: &mut dyn io::Write)
    -> io::Result<u16>
{
    let h = job_i64(loader, job.control, &job.klass, b"getDevMode", output)?;
    if h == 0 { return Ok(DMORIENT_PORTRAIT); }
    unsafe {
        let g = GlobalLock(h as *mut c_void);
        if g.is_null() { return Ok(DMORIENT_PORTRAIT); }
        let buf = std::slice::from_raw_parts(g as *const u8, 220);
        let orient = dm_u16(buf, OFF_DM_ORIENTATION);
        GlobalUnlock(h as *mut c_void);
        Ok(orient)
    }
}

fn set_capabilities<'a>(
    loader: &ClassLoader<'a>,
    job: &JobCtx<'a>,
    print_dc: isize,
    output: &mut dyn io::Write,
) -> io::Result<()> {
    if print_dc == 0 { return Ok(()); }
    unsafe {
        let dc = print_dc as *mut c_void;
        let caps: [(i32, &[u8]); 8] = [
            (PHYSICALWIDTH, b"mPageWidth"),
            (PHYSICALHEIGHT, b"mPageHeight"),
            (LOGPIXELSX, b"mPrintXRes"),
            (LOGPIXELSY, b"mPrintYRes"),
            (PHYSICALOFFSETX, b"mPrintPhysX"),
            (PHYSICALOFFSETY, b"mPrintPhysY"),
            (HORZRES, b"mPrintWidth"),
            (VERTRES, b"mPrintHeight"),
        ];
        // JDK order: pageW, pageH, orientation-fix, xRes, yRes, physX, physY, printW, printH
        set_int_field(loader, job.handle, b"mPageWidth", GetDeviceCaps(dc, PHYSICALWIDTH))?;
        set_int_field(loader, job.handle, b"mPageHeight", GetDeviceCaps(dc, PHYSICALHEIGHT))?;

        if devmode_orientation(loader, job, output)? == DMORIENT_LANDSCAPE {
            // Force portrait + ResetDC (AWT rotates itself).
            let h = job_i64(loader, job.control, &job.klass, b"getDevMode", output)?;
            if h != 0 {
                let g = GlobalLock(h as *mut c_void);
                if !g.is_null() {
                    let mut buf = std::slice::from_raw_parts_mut(g as *mut u8, 220).to_vec();
                    dm_or_fields(&mut buf, DM_ORIENTATION);
                    dm_set_u16(&mut buf, OFF_DM_ORIENTATION, DMORIENT_PORTRAIT);
                    std::ptr::copy_nonoverlapping(buf.as_ptr(), g as *mut u8, 220);
                    ResetDC(dc, buf.as_ptr());
                    GlobalUnlock(h as *mut c_void);
                }
            }
        }

        set_int_field(loader, job.handle, b"mPrintXRes", GetDeviceCaps(dc, LOGPIXELSX))?;
        set_int_field(loader, job.handle, b"mPrintYRes", GetDeviceCaps(dc, LOGPIXELSY))?;
        set_int_field(loader, job.handle, b"mPrintPhysX", GetDeviceCaps(dc, PHYSICALOFFSETX))?;
        set_int_field(loader, job.handle, b"mPrintPhysY", GetDeviceCaps(dc, PHYSICALOFFSETY))?;
        set_int_field(loader, job.handle, b"mPrintWidth", GetDeviceCaps(dc, HORZRES))?;
        set_int_field(loader, job.handle, b"mPrintHeight", GetDeviceCaps(dc, VERTRES))?;
        let _ = caps;
    }
    Ok(())
}


// ---------------------------------------------------------------------------
// WPageDialogPeer._show (port of Java_sun_awt_windows_WPageDialogPeer__1show,
// awt_PrintJob.cpp ~500-720): PageSetupDlgW with a PSD_RETURNDEFAULT pre-pass,
// pageFormatToSetup / retrievePaperInfo / setPaperValues bridges.
// ---------------------------------------------------------------------------

const PSD_MARGINS: u32 = 0x0002;
const PSD_INTHOUSANDTHSOFINCHES: u32 = 0x0004;
const PSD_INHUNDREDTHSOFMILLIMETERS: u32 = 0x0008;
const PSD_RETURNDEFAULT: u32 = 0x0400;
const PSD_ENABLEPAGESETUPHOOK: u32 = 0x2000;
const PSD_DEFAULTMINMARGINS: u32 = 0;

const PAGEFORMAT_PORTRAIT: i32 = 0;
const PAGEFORMAT_LANDSCAPE: i32 = 1;
const PAGEFORMAT_REVERSE_LANDSCAPE: i32 = 2;

// GDI map-mode codes used only as unit selectors in the JDK conversions.
const MM_LOMETRIC: i32 = 2;
const MM_HIMETRIC: i32 = 3;
const MM_HIENGLISH: i32 = 5;

const DM_PAPERLENGTH: u32 = 0x0004;
const DM_PAPERWIDTH: u32 = 0x0008;
const DMPAPER_USER: u16 = 0;

const POINTS_TO_HIENGLISH: f64 = 1000.0 / 72.0;
const POINTS_TO_HIMETRIC: f64 = 2540.0 / 72.0;
const POINTS_TO_LOMETRIC: f64 = 254.0 / 72.0;
const HIENGLISH_TO_POINTS: f64 = 72.0 / 1000.0;
const HIMETRIC_TO_POINTS: f64 = 72.0 / 2540.0;
const LOMETRIC_TO_POINTS: f64 = 72.0 / 254.0;

const LOCALE_USER_DEFAULT: u32 = 0x0400;
const LOCALE_IMEASURE: u32 = 0x000B;

#[repr(C)]
struct PageSetupDlg {
    l_struct_size: u32,
    _pad: u32,
    hwnd_owner: *mut c_void,
    h_dev_mode: *mut c_void,
    h_dev_names: *mut c_void,
    flags: u32,
    pt_paper_size: [i32; 2], // POINT
    rt_min_margin: [i32; 4],
    rt_margin: [i32; 4],
    h_instance: *mut c_void,
    l_cust_data: isize,
    lpfn_page_setup_hook: usize,
    lpfn_page_paint_hook: usize,
    lp_page_setup_template_name: *const u16,
    h_page_setup_template: *mut c_void,
}

impl PageSetupDlg {
    fn new() -> Self {
        Self {
            l_struct_size: std::mem::size_of::<Self>() as u32,
            _pad: 0,
            hwnd_owner: std::ptr::null_mut(),
            h_dev_mode: std::ptr::null_mut(),
            h_dev_names: std::ptr::null_mut(),
            flags: 0,
            pt_paper_size: [0; 2],
            rt_min_margin: [0; 4],
            rt_margin: [0; 4],
            h_instance: std::ptr::null_mut(),
            l_cust_data: 0,
            lpfn_page_setup_hook: 0,
            lpfn_page_paint_hook: 0,
            lp_page_setup_template_name: std::ptr::null(),
            h_page_setup_template: std::ptr::null_mut(),
        }
    }
}

unsafe extern "system" {
    fn PageSetupDlgW(psd: *mut PageSetupDlg) -> i32;
    fn CreateDCW(driver: *const u16, device: *const u16, output: *const u16,
                  initdata: *const c_void) -> *mut c_void;
    fn GetLocaleInfoW(lcid: u32, lctype: u32, buf: *mut u16, cch: i32) -> i32;
}

fn read_i32_field(loader: &ClassLoader, handle: usize, name: &[u8]) -> Option<i32> {
    let objects = loader.borrow_objects();
    let object = objects.get(handle)?;
    let slot = object.klass.instanceField(name, b"I").ok()? as usize;
    match object.fields.get(slot) {
        Some(Value::Int(v)) => Some(*v),
        Some(Value::Long(v)) => Some(*v as i32),
        _ => None,
    }
}

/// Call a public method on a Java object (PageFormat/Paper).
fn java_obj_call<'a>(
    loader: &ClassLoader<'a>,
    obj: usize,
    name: &[u8],
    desc: &[u8],
    args: &[Value<'a>],
    output: &mut dyn io::Write,
) -> io::Result<Option<Value<'a>>> {
    let Some(klass) = obj_klass(loader, obj) else { return Ok(None) };
    bytecodeInterpreter::initialize(loader, &klass, output, 0)?;
    let mut call = JavaCallArguments::with_receiver(Value::Object(obj));
    for a in args {
        call.push_oop(*a);
    }
    JavaCalls::call_virtual(loader, &klass, name, desc, &call, output)
}

fn java_obj_i32<'a>(
    loader: &ClassLoader<'a>,
    obj: usize,
    name: &[u8],
    output: &mut dyn io::Write,
) -> io::Result<i32> {
    Ok(match java_obj_call(loader, obj, name, b"()I", &[], output)? {
        Some(Value::Int(v)) => v,
        Some(Value::Long(v)) => v as i32,
        _ => 0,
    })
}

fn java_obj_double<'a>(
    loader: &ClassLoader<'a>,
    obj: usize,
    name: &[u8],
    output: &mut dyn io::Write,
) -> io::Result<f64> {
    Ok(match java_obj_call(loader, obj, name, b"()D", &[], output)? {
        Some(Value::Double(v)) => v,
        Some(Value::Long(v)) => v as f64,
        Some(Value::Int(v)) => v as f64,
        _ => 0.0,
    })
}

fn java_obj_void<'a>(
    loader: &ClassLoader<'a>,
    obj: usize,
    name: &[u8],
    desc: &[u8],
    args: &[Value<'a>],
    output: &mut dyn io::Write,
) -> io::Result<()> {
    java_obj_call(loader, obj, name, desc, args, output)?;
    Ok(())
}

// ---- PageFormat / Paper bridges ----

fn page_get_paper<'a>(
    loader: &ClassLoader<'a>, page: usize, output: &mut dyn io::Write,
) -> io::Result<Option<usize>> {
    match java_obj_call(loader, page, b"getPaper", b"()Ljava/awt/print/Paper;", &[], output)? {
        Some(Value::Object(h)) => Ok(Some(h)),
        _ => Ok(None),
    }
}

fn page_set_paper<'a>(
    loader: &ClassLoader<'a>, page: usize, paper: usize, output: &mut dyn io::Write,
) -> io::Result<()> {
    java_obj_void(loader, page, b"setPaper", b"(Ljava/awt/print/Paper;)V",
                  &[Value::Object(paper)], output)
}

fn page_get_orientation<'a>(
    loader: &ClassLoader<'a>, page: usize, output: &mut dyn io::Write,
) -> io::Result<i32> {
    java_obj_i32(loader, page, b"getOrientation", output)
}

fn page_set_orientation<'a>(
    loader: &ClassLoader<'a>, page: usize, orient: i32, output: &mut dyn io::Write,
) -> io::Result<()> {
    java_obj_void(loader, page, b"setOrientation", b"(I)V", &[Value::Int(orient)], output)
}

/// getPaperValues — margins in points (widthAsMargin = FALSE).
struct PaperValues {
    width: f64,
    height: f64,
    mx: f64,
    my: f64,
    mw: f64,
    mh: f64,
}

fn paper_get_values<'a>(
    loader: &ClassLoader<'a>, paper: usize, output: &mut dyn io::Write,
) -> io::Result<PaperValues> {
    let width = java_obj_double(loader, paper, b"getWidth", output)?;
    let height = java_obj_double(loader, paper, b"getHeight", output)?;
    let mx = java_obj_double(loader, paper, b"getImageableX", output)?.max(0.0);
    let my = java_obj_double(loader, paper, b"getImageableY", output)?.max(0.0);
    let mw = java_obj_double(loader, paper, b"getImageableWidth", output)?.max(0.0);
    let mh = java_obj_double(loader, paper, b"getImageableHeight", output)?.max(0.0);
    Ok(PaperValues { width, height, mx, my, mw, mh })
}

/// setPaperValues — convert units→points, call Paper.setSize/setImageableArea.
fn paper_set_values<'a>(
    loader: &ClassLoader<'a>, paper: usize,
    paper_size: [i32; 2], margins: [i32; 4], units: i32,
    output: &mut dyn io::Write,
) -> io::Result<()> {
    let pw = convert_to_points(paper_size[0] as i64, units);
    let ph = convert_to_points(paper_size[1] as i64, units);
    java_obj_void(loader, paper, b"setSize", b"(DD)V",
                  &[Value::Double(pw), Value::Double(ph)], output)?;
    let x = convert_to_points(margins[0] as i64, units);
    let y = convert_to_points(margins[1] as i64, units);
    let iw = paper_size[0] as i64 - margins[0] as i64 - margins[2] as i64;
    let ih = paper_size[1] as i64 - margins[1] as i64 - margins[3] as i64;
    let w = convert_to_points(iw, units);
    let h = convert_to_points(ih, units);
    java_obj_void(loader, paper, b"setImageableArea", b"(DDDD)V",
                  &[Value::Double(x), Value::Double(y),
                    Value::Double(w), Value::Double(h)], output)
}

fn convert_from_points(value: f64, units: i32) -> i64 {
    let conv = match units {
        MM_HIENGLISH => POINTS_TO_HIENGLISH,
        MM_HIMETRIC => POINTS_TO_HIMETRIC,
        MM_LOMETRIC => POINTS_TO_LOMETRIC,
        _ => return 0,
    };
    (value * conv + 0.5) as i64
}

fn convert_to_points(value: i64, units: i32) -> f64 {
    let conv = match units {
        MM_HIENGLISH => HIENGLISH_TO_POINTS,
        MM_HIMETRIC => HIMETRIC_TO_POINTS,
        MM_LOMETRIC => LOMETRIC_TO_POINTS,
        _ => return 0.0,
    };
    conv * value as f64
}

// ---- DEVMODE helpers ----

fn devmode_orientation_from_hglobal(h: *mut c_void) -> u16 {
    if h.is_null() { return DMORIENT_PORTRAIT; }
    unsafe {
        let g = GlobalLock(h);
        if g.is_null() { return DMORIENT_PORTRAIT; }
        let buf = std::slice::from_raw_parts(g as *const u8, 220);
        let orient = if dm_u32(buf, OFF_DM_FIELDS) & DM_ORIENTATION != 0 {
            dm_u16(buf, OFF_DM_ORIENTATION)
        } else {
            DMORIENT_PORTRAIT
        };
        GlobalUnlock(h);
        orient
    }
}

fn set_orientation_in_devmode(h: *mut c_void, is_portrait: bool) {
    if h.is_null() { return; }
    unsafe {
        let g = GlobalLock(h);
        if g.is_null() { return; }
        let buf = std::slice::from_raw_parts_mut(g as *mut u8, 220);
        dm_set_u16(buf, OFF_DM_ORIENTATION,
                   if is_portrait { DMORIENT_PORTRAIT } else { DMORIENT_LANDSCAPE });
        dm_or_fields(buf, DM_ORIENTATION);
        GlobalUnlock(h);
    }
}

/// Parse DEVNAMES → (printer_name, port_name) as NUL-terminated UTF-16 vecs
/// (driver string omitted — not needed by the page dialog paths).
fn devnames_printer_port(h: *mut c_void) -> (Vec<u16>, Vec<u16>) {
    if h.is_null() { return (Vec::new(), Vec::new()); }
    unsafe {
        let g = GlobalLock(h);
        if g.is_null() { return (Vec::new(), Vec::new()); }
        let size = GlobalSize(h);
        let buf = std::slice::from_raw_parts(g as *const u8, size);
        if buf.len() < 6 {
            GlobalUnlock(h);
            return (Vec::new(), Vec::new());
        }
        let wdev = u16::from_le_bytes([buf[0], buf[1]]) as usize;
        let wout = u16::from_le_bytes([buf[2], buf[3]]) as usize;
        let read_wstr = |byte_off: usize| -> Vec<u16> {
            let mut v = Vec::new();
            let mut p = byte_off;
            while p + 1 < size {
                let c = u16::from_le_bytes([buf[p], buf[p + 1]]);
                if c == 0 { break; }
                v.push(c);
                p += 2;
            }
            v
        };
        let printer = read_wstr(wdev * 2);
        let port = read_wstr(wout * 2);
        GlobalUnlock(h);
        (printer, port)
    }
}

/// matchPaperSize — find closest DC_PAPERSIZE for origWid/origHgt (points),
/// update DEVMODE + ResetDC. `paper_size` is the in/out hint (mPrintPaperSize).
/// Returns (new_wid, new_hgt, paper_size_id).
fn match_paper_size(
    print_dc: *mut c_void,
    h_devmode: *mut c_void,
    h_devnames: *mut c_void,
    orig_wid: f64,
    orig_hgt: f64,
    mut paper_size: u16,
) -> (f64, f64, u16) {
    const EPSILON: f64 = 3.6;
    const TOLERANCE: f64 = 72.0;
    let mut new_wid = orig_wid;
    let mut new_hgt = orig_hgt;

    unsafe {
        // Fast path: current DC paper already matches.
        if !print_dc.is_null() {
            let xres = GetDeviceCaps(print_dc, LOGPIXELSX).max(1) as f64;
            let yres = GetDeviceCaps(print_dc, LOGPIXELSY).max(1) as f64;
            let paper_w = GetDeviceCaps(print_dc, PHYSICALWIDTH).max(0) as f64 * 72.0 / xres;
            let paper_h = GetDeviceCaps(print_dc, PHYSICALHEIGHT).max(0) as f64 * 72.0 / yres;
            if (orig_wid - paper_w).abs() < EPSILON
                && (orig_hgt - paper_h).abs() < EPSILON
                && paper_size == 0
            {
                if !h_devmode.is_null() {
                    let g = GlobalLock(h_devmode);
                    if !g.is_null() {
                        let buf = std::slice::from_raw_parts(g as *const u8, 220);
                        if dm_u32(buf, OFF_DM_FIELDS) & DM_PAPERSIZE != 0 {
                            paper_size = dm_u16(buf, OFF_DM_PAPER_SIZE);
                        }
                        GlobalUnlock(h_devmode);
                    }
                }
                return (new_wid, new_hgt, paper_size);
            }
        }

        let (printer_w, port_w) = devnames_printer_port(h_devnames);

        let num = DeviceCapabilitiesW(printer_w.as_ptr(), port_w.as_ptr(), 3,
                                      std::ptr::null_mut(), std::ptr::null());
        let mut papers: Vec<u16> = Vec::new();
        let mut sizes: Vec<i32> = Vec::new();
        if num > 0 {
            let n = num as usize;
            papers = vec![0u16; n];
            sizes = vec![0i32; n * 2];
            DeviceCapabilitiesW(printer_w.as_ptr(), port_w.as_ptr(), 2,
                                papers.as_mut_ptr(), std::ptr::null());
            DeviceCapabilitiesW(printer_w.as_ptr(), port_w.as_ptr(), 3,
                                sizes.as_mut_ptr() as *mut u16, std::ptr::null());
        }

        let mut closest_wid = 0.0f64;
        let mut closest_hgt = 0.0f64;
        let mut closest_match: u16 = 0;
        if !sizes.is_empty() {
            let mut least = orig_wid * orig_wid + orig_hgt * orig_hgt;
            for i in 0..papers.len() {
                let widpts = sizes[i * 2] as f64 * LOMETRIC_TO_POINTS;
                let hgtpts = sizes[i * 2 + 1] as f64 * LOMETRIC_TO_POINTS;
                if (orig_wid - widpts).abs() < EPSILON
                    && (orig_hgt - hgtpts).abs() < EPSILON
                    && (paper_size == 0 || papers[i] == paper_size)
                {
                    closest_wid = orig_wid;
                    closest_hgt = orig_hgt;
                    closest_match = papers[i];
                    break;
                }
                let dw = (widpts - orig_wid).abs();
                let dh = (hgtpts - orig_hgt).abs();
                let ls = dw * dw + dh * dh;
                if dw < TOLERANCE && dh < TOLERANCE && ls < least {
                    least = ls;
                    closest_wid = widpts;
                    closest_hgt = hgtpts;
                    closest_match = papers[i];
                }
            }
        }

        if closest_wid > 0.0 { new_wid = closest_wid; }
        if closest_hgt > 0.0 { new_hgt = closest_hgt; }
        paper_size = closest_match;

        if !print_dc.is_null() && !h_devmode.is_null() && closest_match != 0 {
            let g = GlobalLock(h_devmode);
            if !g.is_null() {
                let buf = std::slice::from_raw_parts_mut(g as *mut u8, 220);
                if dm_u16(buf, OFF_DM_PAPER_SIZE) != closest_match {
                    dm_or_fields(buf, DM_PAPERSIZE);
                    dm_set_u16(buf, OFF_DM_PAPER_SIZE, closest_match);
                    ResetDC(print_dc, buf.as_ptr());
                }
                GlobalUnlock(h_devmode);
            }
        }
    }
    (new_wid, new_hgt, paper_size)
}

/// getPrintableArea — ResetDC + GetDeviceCaps → margins in inches.
fn get_printable_area(hdc: *mut c_void, h_devmode: *mut c_void) -> Option<[f64; 4]> {
    if hdc.is_null() || h_devmode.is_null() { return None; }
    unsafe {
        let g = GlobalLock(h_devmode);
        if g.is_null() { return None; }
        ResetDC(hdc, g as *const u8);
        let left = GetDeviceCaps(hdc, PHYSICALOFFSETX).max(0) as f64;
        let top = GetDeviceCaps(hdc, PHYSICALOFFSETY).max(0) as f64;
        let width = GetDeviceCaps(hdc, HORZRES).max(0) as f64;
        let height = GetDeviceCaps(hdc, VERTRES).max(0) as f64;
        let resx = GetDeviceCaps(hdc, LOGPIXELSX).max(1) as f64;
        let resy = GetDeviceCaps(hdc, LOGPIXELSY).max(1) as f64;
        GlobalUnlock(h_devmode);
        Some([left / resx, top / resy, width / resx, height / resy])
    }
}

/// retrievePaperInfo — setup fields → paperSize(pts), margins(units), orient.
fn retrieve_paper_info(
    setup: &PageSetupDlg,
    hdc: *mut c_void,
) -> ([i32; 2], [i32; 4], i32) {
    let mut paper_size = setup.pt_paper_size;
    let mut margins = setup.rt_margin;
    let mut gdi_orient = DMORIENT_PORTRAIT as i32;
    let mut orient_known = false;

    if !setup.h_dev_mode.is_null() {
        gdi_orient = devmode_orientation_from_hglobal(setup.h_dev_mode) as i32;
        orient_known = true;
    }
    if !orient_known && paper_size[0] > paper_size[1] {
        gdi_orient = DMORIENT_LANDSCAPE as i32;
    }

    let units = if setup.flags & PSD_INTHOUSANDTHSOFINCHES != 0 {
        MM_HIENGLISH
    } else {
        MM_HIMETRIC
    };

    if let Some(dm) = get_printable_area(hdc, setup.h_dev_mode) {
        let mut dev_margin = [0i64; 4]; // left, top, right, bottom
        dev_margin[0] = convert_from_points(dm[0] * 72.0, units);
        dev_margin[1] = convert_from_points(dm[1] * 72.0, units);
        dev_margin[3] = paper_size[1] as i64
            - convert_from_points(dm[3] * 72.0, units) - dev_margin[1];
        dev_margin[2] = paper_size[0] as i64
            - convert_from_points(dm[2] * 72.0, units) - dev_margin[0];
        for i in 0..4 {
            if (margins[i] as i64) < dev_margin[i] {
                margins[i] = dev_margin[i] as i32;
            }
        }
    }

    if gdi_orient != DMORIENT_PORTRAIT as i32 {
        let t = paper_size[0];
        paper_size[0] = paper_size[1];
        paper_size[1] = t;
        // JDK: left=rtMargin.top, right=rtMargin.bottom,
        //      top=rtMargin.right, bottom=rtMargin.left
        margins = [
            setup.rt_margin[1],
            setup.rt_margin[2],
            setup.rt_margin[3],
            setup.rt_margin[0],
        ];
    }

    let orient = if gdi_orient == DMORIENT_PORTRAIT as i32 {
        PAGEFORMAT_PORTRAIT
    } else {
        PAGEFORMAT_LANDSCAPE
    };
    (paper_size, margins, orient)
}

/// pageFormatToSetup — push PageFormat orientation/paper/margins into setup.
fn page_format_to_setup<'a>(
    loader: &ClassLoader<'a>,
    job: &JobCtx<'a>,
    page: usize,
    setup: &mut PageSetupDlg,
    hdc: *mut c_void,
    output: &mut dyn io::Write,
) -> io::Result<bool> {
    let orient = page_get_orientation(loader, page, output)?;
    if orient < 0 { return Ok(false); }
    set_orientation_in_devmode(setup.h_dev_mode, orient == PAGEFORMAT_PORTRAIT);

    let units = if setup.flags & PSD_INTHOUSANDTHSOFINCHES != 0 {
        MM_HIENGLISH
    } else {
        MM_HIMETRIC
    };
    let Some(paper) = page_get_paper(loader, page, output)? else { return Ok(false) };
    let pv = paper_get_values(loader, paper, output)?;

    setup.pt_paper_size[0] = convert_from_points(pv.width, units) as i32;
    setup.pt_paper_size[1] = convert_from_points(pv.height, units) as i32;

    if !setup.h_dev_mode.is_null() {
        // getPrintPaperSize: mPrintPaperSize field (WORD in/out hint).
        let mut ps = read_i32_field(loader, job.handle, b"mPrintPaperSize")
            .map(|v| v as u16).unwrap_or(0);
        let (_nw, _nh, out_ps) =
            match_paper_size(hdc, setup.h_dev_mode, setup.h_dev_names,
                             pv.width, pv.height, ps);
        ps = out_ps;
        unsafe {
            let g = GlobalLock(setup.h_dev_mode);
            if !g.is_null() {
                let buf = std::slice::from_raw_parts_mut(g as *mut u8, 220);
                if ps != 0 {
                    dm_or_fields(buf, DM_PAPERSIZE);
                    dm_set_u16(buf, OFF_DM_PAPER_SIZE, ps);
                } else {
                    // DMPAPER_USER: size in 0.1mm (MM_LOMETRIC)
                    dm_or_fields(buf, DM_PAPERLENGTH | DM_PAPERWIDTH | DM_PAPERSIZE);
                    dm_set_u16(buf, OFF_DM_PAPER_SIZE, DMPAPER_USER);
                    let pw = convert_from_points(pv.width, MM_LOMETRIC) as i16;
                    let pl = convert_from_points(pv.height, MM_LOMETRIC) as i16;
                    dm_set_u16(buf, OFF_DM_PAPER_WIDTH, pw as u16);
                    dm_set_u16(buf, OFF_DM_PAPER_LENGTH, pl as u16);
                }
                GlobalUnlock(setup.h_dev_mode);
            }
        }
    }

    let (mx, my, mw, mh) = (pv.mx, pv.my, pv.mw, pv.mh);
    if orient == PAGEFORMAT_PORTRAIT {
        setup.rt_margin[0] = convert_from_points(mx, units) as i32;
        setup.rt_margin[1] = convert_from_points(my, units) as i32;
        setup.rt_margin[2] = convert_from_points(mw, units) as i32;
        setup.rt_margin[3] = convert_from_points(mh, units) as i32;
    } else if orient == PAGEFORMAT_LANDSCAPE {
        setup.rt_margin[0] = convert_from_points(mh, units) as i32;
        setup.rt_margin[1] = convert_from_points(mx, units) as i32;
        setup.rt_margin[2] = convert_from_points(my, units) as i32;
        setup.rt_margin[3] = convert_from_points(mw, units) as i32;
    } else {
        // reverse landscape
        setup.rt_margin[0] = convert_from_points(my, units) as i32;
        setup.rt_margin[1] = convert_from_points(mw, units) as i32;
        setup.rt_margin[2] = convert_from_points(mh, units) as i32;
        setup.rt_margin[3] = convert_from_points(mx, units) as i32;
    }
    Ok(true)
}

/// pageDlgHook — WM_INITDIALOG/WM_DESTROY for the page setup dialog.
/// Reuses the print-dialog ctx/wndproc plumbing (same peer protocol).
unsafe extern "system" fn page_dialog_hook(
    hdlg: *mut c_void, msg: u32, _w: usize, l: isize,
) -> usize {
    if msg == WM_INITDIALOG {
        SetForegroundWindow(hdlg);
        let psd = l as *const PageSetupDlg;
        let peer = (*psd).l_cust_data as usize;
        if let Some(c) = ctx() {
            debug_assert_eq!(c.peer, peer);
            peer_set_hwnd(peer, c.loader, hdlg as isize);
        }
        SetPropW(hdlg, wide_static("AwtPrintPeer").as_ptr(), peer as *mut c_void);
        let style = GetClassLongW(hdlg, GCL_STYLE);
        SetClassLongW(hdlg, GCL_STYLE, (style & !CS_SAVEBITS) as usize);
        SetFocus(hdlg);
        let old = SetWindowLongPtrW(hdlg, GWLP_WNDPROC, print_dialog_wndproc as usize as isize);
        if old != 0 {
            OLD_WNDPROCS.lock().unwrap().get_or_insert_with(HashMap::new)
                .insert(hdlg as usize, old as usize);
        }
    } else if msg == WM_DESTROY {
        let old = OLD_WNDPROCS.lock().unwrap().as_ref()
            .and_then(|m| m.get(&(hdlg as usize)).copied());
        if let Some(old) = old {
            let _ = SetWindowLongPtrW(hdlg, GWLP_WNDPROC, old as isize);
            OLD_WNDPROCS.lock().unwrap().as_mut().unwrap().remove(&(hdlg as usize));
        }
        RemovePropW(hdlg, wide_static("AwtPrintPeer").as_ptr());
    }
    0
}

/// Locale measurement system: PSD_INTHOUSANDTHSOFINCHES vs
/// PSD_INHUNDREDTHSOFMILLIMETERS ("0" → metric).
fn psd_measure_flag() -> u32 {
    unsafe {
        let mut buf = [0u16; 8];
        let sz = GetLocaleInfoW(LOCALE_USER_DEFAULT, LOCALE_IMEASURE,
                                buf.as_mut_ptr(), buf.len() as i32);
        if sz > 0 && buf[0] == '0' as u16 {
            PSD_INHUNDREDTHSOFMILLIMETERS
        } else {
            PSD_INTHOUSANDTHSOFINCHES
        }
    }
}

/// Port of Java_sun_awt_windows_WPageDialogPeer__1show.
pub(crate) fn show_page_dialog<'a>(
    loader: &ClassLoader<'a>,
    peer: usize,
    output: &mut dyn io::Write,
    _depth: usize,
) -> io::Result<bool> {
    let Some(target) = read_obj_field(loader, peer, b"target", b"Ljava/awt/Component;") else {
        return Ok(false);
    };
    let parent = read_obj_field(loader, peer, b"parent", b"Lsun/awt/windows/WComponentPeer;");
    let Some(page) = read_obj_field(loader, target, b"page", b"Ljava/awt/print/PageFormat;") else {
        return Ok(false);
    };
    let Some(control) = read_obj_field(loader, target, b"pjob", b"Ljava/awt/print/PrinterJob;") else {
        return Ok(false);
    };
    let Some(klass) = obj_klass(loader, control) else { return Ok(false) };
    bytecodeInterpreter::initialize(loader, &klass, output, 0)?;
    let job = JobCtx { control: Value::Object(control), klass, handle: control };

    let awt_parent_hwnd = parent
        .map(|p| crate::share::prims::awtWinNatives::peer_hwnd_of(loader, p))
        .unwrap_or(0);

    let mut setup = PageSetupDlg::new();
    setup.l_cust_data = peer as isize;

    // hwndOwner — same rule as the print dialog.
    let parent_id = job_i64(loader, job.control, &job.klass, b"getParentWindowID", output)?;
    unsafe {
        if parent_id != 0 && IsWindow(parent_id as *mut c_void) != 0 {
            setup.hwnd_owner = parent_id as *mut c_void;
        } else if awt_parent_hwnd != 0 {
            setup.hwnd_owner = toolkit_hwnd() as *mut c_void;
        }
    }

    setup.flags = PSD_RETURNDEFAULT | PSD_DEFAULTMINMARGINS;
    setup.lpfn_page_setup_hook = page_dialog_hook as usize;

    // First pass: RETURNDEFAULT → default devmode/devnames/paper/margins.
    let old_mode = job_i64(loader, job.control, &job.klass, b"getPrintHDMode", output)?;
    let old_names = job_i64(loader, job.control, &job.klass, b"getPrintHDName", output)?;
    if old_mode == 0 || old_names == 0 {
        unsafe { PageSetupDlgW(&mut setup) };
        if setup.h_dev_mode.is_null() && setup.h_dev_names.is_null() {
            return Ok(false); // no default printer
        }
    } else {
        setup.flags |= psd_measure_flag();
        setup.h_dev_mode = old_mode as *mut c_void;
        setup.h_dev_names = old_names as *mut c_void;
    }

    let print_dc = job_i64(loader, job.control, &job.klass, b"getPrintDC", output)? as *mut c_void;
    if !page_format_to_setup(loader, &job, page, &mut setup, print_dc, output)? {
        return Ok(false);
    }

    setup.lpfn_page_setup_hook = page_dialog_hook as usize;
    setup.flags = PSD_ENABLEPAGESETUPHOOK | PSD_MARGINS | psd_measure_flag();

    set_ctx(peer, loader as *const _ as usize);
    let ret = unsafe { PageSetupDlgW(&mut setup) != 0 };
    clear_ctx();
    if !ret {
        return Ok(false);
    }

    let Some(paper) = page_get_paper(loader, page, output)? else {
        return Ok(false);
    };
    let units = if setup.flags & PSD_INTHOUSANDTHSOFINCHES != 0 {
        MM_HIENGLISH
    } else {
        MM_HIMETRIC
    };

    // Printer may have changed → recreate the print DC for the current printer.
    if !setup.h_dev_names.is_null() {
        unsafe {
            let names = GlobalLock(setup.h_dev_names);
            if !names.is_null() {
                let buf = std::slice::from_raw_parts(names as *const u8, GlobalSize(setup.h_dev_names));
                if buf.len() >= 6 {
                    let wdev = u16::from_le_bytes([buf[0], buf[1]]) as usize;
                    let printer = buf_wstr(buf, wdev * 2, names as usize)
                        .map(|s| wide(&s));
                    if let Some(pw) = printer {
                        let spool = wide_static("WINSPOOL");
                        let new_dc = CreateDCW(spool.as_ptr(), pw.as_ptr(),
                                               std::ptr::null(), std::ptr::null());
                        if !new_dc.is_null() {
                            let old_dc = job_i64(loader, job.control, &job.klass,
                                                 b"getPrintDC", output)?;
                            if old_dc != 0 {
                                DeleteDC(old_dc as *mut c_void);
                            }
                            job_void(loader, job.control, &job.klass, b"setPrintDC",
                                     b"(J)V", &[Value::Long(new_dc as i64)], output)?;
                        }
                    }
                }
                GlobalUnlock(setup.h_dev_names);
            }
        }
    }

    let print_dc = job_i64(loader, job.control, &job.klass, b"getPrintDC", output)? as *mut c_void;
    let (paper_size, margins, orient) = retrieve_paper_info(&setup, print_dc);

    paper_set_values(loader, paper, paper_size, margins, units, output)?;
    page_set_paper(loader, page, paper, output)?;
    page_set_orientation(loader, page, orient, output)?;

    // mPrintPaperSize from DEVMODE dmPaperSize.
    if !setup.h_dev_mode.is_null() {
        unsafe {
            let g = GlobalLock(setup.h_dev_mode);
            if !g.is_null() {
                let buf = std::slice::from_raw_parts(g as *const u8, 220);
                if dm_u32(buf, OFF_DM_FIELDS) & DM_PAPERSIZE != 0 {
                    let sz = dm_u16(buf, OFF_DM_PAPER_SIZE) as i32;
                    set_int_field(loader, job.handle, b"mPrintPaperSize", sz)?;
                }
                GlobalUnlock(setup.h_dev_mode);
            }
        }
    }

    // Swap hDevMode/hDevNames into the job.
    let cur = job_i64(loader, job.control, &job.klass, b"getPrintHDMode", output)?;
    if setup.h_dev_mode as i64 != cur {
        job_void(loader, job.control, &job.klass, b"setPrintHDMode",
                 b"(J)V", &[Value::Long(setup.h_dev_mode as i64)], output)?;
    }
    let cur = job_i64(loader, job.control, &job.klass, b"getPrintHDName", output)?;
    if setup.h_dev_names as i64 != cur {
        job_void(loader, job.control, &job.klass, b"setPrintHDName",
                 b"(J)V", &[Value::Long(setup.h_dev_names as i64)], output)?;
    }
    Ok(true)
}

// ---------------------------------------------------------------------------
// WPrinterJob print pipeline (port of awt_PrintJob.cpp WPrinterJob section)
// ---------------------------------------------------------------------------

unsafe extern "system" {
    fn StartDocW(hdc: *mut c_void, docinfo: *const DocInfoW) -> i32;
    fn EndDoc(hdc: *mut c_void) -> i32;
    fn AbortDoc(hdc: *mut c_void) -> i32;
    fn StartPage(hdc: *mut c_void) -> i32;
    fn EndPage(hdc: *mut c_void) -> i32;
    fn SelectObject(hdc: *mut c_void, obj: *mut c_void) -> *mut c_void;
    fn CreateSolidBrush(color: u32) -> *mut c_void;
    fn CreatePen(style: u32, width: i32, color: u32) -> *mut c_void;
    fn ExtCreatePen(pen_style: u32, width: u32, logbrush: *const LogBrush,
                    count: u32, styles: *const u32) -> *mut c_void;
    fn DeleteObject(obj: *mut c_void) -> i32;
    fn GetStockObject(index: i32) -> *mut c_void;
    fn FillRect(hdc: *mut c_void, rect: *const RectI, brush: *mut c_void) -> i32;
    fn Polyline(hdc: *mut c_void, points: *const PointI, count: u32) -> i32;
    fn BeginPath(hdc: *mut c_void) -> i32;
    fn EndPath(hdc: *mut c_void) -> i32;
    fn FillPath(hdc: *mut c_void) -> i32;
    fn CloseFigure(hdc: *mut c_void) -> i32;
    fn LineTo(hdc: *mut c_void, x: i32, y: i32) -> i32;
    fn MoveToEx(hdc: *mut c_void, x: i32, y: i32, prev: *mut PointI) -> i32;
    fn PolyBezierTo(hdc: *mut c_void, points: *const PointI, count: u32) -> i32;
    fn SelectClipPath(hdc: *mut c_void, mode: u32) -> i32;
    fn SetPolyFillMode(hdc: *mut c_void, mode: i32) -> i32;
    fn SetGraphicsMode(hdc: *mut c_void, mode: i32) -> i32;
    fn ModifyWorldTransform(hdc: *mut c_void, xform: *const Xform, mode: u32) -> i32;
    fn GetWorldTransform(hdc: *mut c_void, xform: *mut Xform) -> i32;
    fn SetWorldTransform(hdc: *mut c_void, xform: *const Xform) -> i32;
    fn GetCurrentPositionEx(hdc: *mut c_void, pt: *mut PointI) -> i32;
    fn CreateFontIndirectW(lplf: *const LogFontW) -> *mut c_void;
    fn EnumFontFamiliesExW(hdc: *mut c_void, lf: *const LogFontW,
                           proc_: unsafe extern "system" fn(*const u8, *const u8,
                                                           i32, isize) -> i32,
                           param: isize, flags: u32) -> i32;
    fn GetTextMetricsW(hdc: *mut c_void, tm: *mut TextMetricW) -> i32;
    fn SetTextColor(hdc: *mut c_void, color: u32) -> u32;
    fn SetTextAlign(hdc: *mut c_void, align: u32) -> u32;
    fn SetBkMode(hdc: *mut c_void, mode: i32) -> i32;
    fn ExtTextOutW(hdc: *mut c_void, x: i32, y: i32, options: u32,
                   rect: *const RectI, text: *const u16, len: u32,
                   dx: *const i32) -> i32;
    fn GetTextExtentPoint32W(hdc: *mut c_void, text: *const u16, len: i32,
                             size: *mut SizeI) -> i32;
    fn StretchDIBits(hdc: *mut c_void, x: i32, y: i32, w: i32, h: i32,
                     sx: i32, sy: i32, sw: i32, sh: i32,
                     bits: *const u8, bmi: *const u8, usage: u32, rop: u32) -> i32;
    fn SetDIBitsToDevice(hdc: *mut c_void, x: i32, y: i32, w: i32, h: i32,
                         sx: i32, sy: i32, start: u32, lines: u32,
                         bits: *const u8, bmi: *const u8, usage: u32) -> i32;
}

const PS_SOLID: u32 = 0;
const PS_GEOMETRIC: u32 = 0x00010000;
const RGN_COPY: u32 = 1;
const GM_ADVANCED: i32 = 2;
const MWT_RIGHTMULTIPLY: u32 = 2;
const TA_BASELINE: u32 = 24;
const TA_LEFT: u32 = 0;
const TRANSPARENT: i32 = 1;
const DIB_RGB_COLORS: u32 = 0;
const SRCCOPY: u32 = 0x00CC0020;
const ETO_GLYPH_INDEX: u32 = 0x0010;
const J2D_ETO_PDY: u32 = 0x2000;
const BLACK_BRUSH: i32 = 4;
const BLACK_PEN: i32 = 4;
const SYSTEM_FONT: i32 = 13;
const FW_REGULAR: i32 = 400;
const FW_BOLD: i32 = 700;
const EMBOLDEN_WEIGHT: i32 = 100;
const MAX_FONT_WEIGHT: i32 = 1000;
const DEFAULT_CHARSET: u8 = 1;
const IDCANCEL_DLG: i32 = 2;
const DM_IN_BUFFER: u32 = 0x00000001;
const DM_OUT_BUFFER: u32 = 0x00000002;
const DM_IN_PROMPT: u32 = 0x00000004;
const DC_FIELDS_CAP: i32 = 0x00020000;
const DC_ORIENTATION_CAP: i32 = 108;
const ERROR_CANCELLED: u32 = 1223;
const SET_COLLATED: u32 = 0x00001000;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct PointI { x: i32, y: i32 }
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RectI { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct SizeI { cx: i32, cy: i32 }
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Xform {
    e_m11: f32, e_m12: f32, e_m21: f32, e_m22: f32, e_dx: f32, e_dy: f32,
}
#[repr(C)]
struct LogBrush { lb_style: u32, lb_color: u32, lb_hatch: usize }
#[repr(C)]
struct DocInfoW {
    cb_size: u32,
    _pad: u32,
    lpsz_doc_name: *const u16,
    lpsz_output: *const u16,
    lpsz_datatype: *const u16,
    fw_type: u32,
    _pad2: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct LogFontW {
    lf_height: i32,
    lf_width: i32,
    lf_escapement: i32,
    lf_orientation: i32,
    lf_weight: i32,
    lf_italic: u8,
    lf_underline: u8,
    lf_strike_out: u8,
    lf_char_set: u8,
    lf_out_precision: u8,
    lf_clip_precision: u8,
    lf_quality: u8,
    lf_pitch_and_family: u8,
    lf_face_name: [u16; 32],
}
#[repr(C)]
struct TextMetricW {
    tm_height: i32, tm_ascent: i32, tm_descent: i32, tm_internal_leading: i32,
    tm_external_leading: i32, tm_ave_char_width: i32, tm_max_char_width: i32,
    tm_weight: i32, tm_overhang: i32, tm_digitized_ascender: i32,
    tm_digitized_descender: i32, tm_first_char: i32, tm_last_char: i32,
    tm_default_char: i32, tm_break_char: i32, tm_italic: u8, tm_underlined: u8,
    tm_struck_out: u8, tm_pitch_and_family: u8, tm_char_set: u8,
}

fn round_to_long(v: f32) -> i32 { v.round() as i32 }
fn round_to_int(v: f32) -> i32 { v.round() as i32 }

fn arg_i64(v: Option<&Value>) -> i64 {
    match v { Some(Value::Long(x)) => *x, Some(Value::Int(x)) => i64::from(*x), _ => 0 }
}
fn arg_i32(v: Option<&Value>) -> i32 {
    match v { Some(Value::Int(x)) => *x, Some(Value::Long(x)) => *x as i32, _ => 0 }
}
fn arg_f32(v: Option<&Value>) -> f32 {
    match v {
        Some(Value::Float(x)) => *x,
        Some(Value::Double(x)) => *x as f32,
        Some(Value::Int(x)) => *x as f32,
        _ => 0.0,
    }
}
fn arg_f64(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Double(x)) => *x,
        Some(Value::Float(x)) => f64::from(*x),
        Some(Value::Int(x)) => f64::from(*x),
        _ => 0.0,
    }
}
fn arg_obj(v: Option<&Value>) -> Option<usize> {
    match v { Some(Value::Object(h)) => Some(*h), _ => None }
}
fn arg_bool(v: Option<&Value>) -> bool { arg_i32(v) != 0 }

fn java_string(loader: &ClassLoader, v: Option<&Value>) -> Option<String> {
    let h = arg_obj(v)?;
    match super::stringNatives::string(loader, Value::Object(h)) {
        Ok(Some(c)) => Some(c.into_owned()),
        _ => None,
    }
}

fn prim_vec<T: Clone>(loader: &ClassLoader, v: Option<&Value>,
                      pick: fn(&TypeArrayOop) -> Option<&Vec<T>>) -> Option<Vec<T>> {
    let h = match v { Some(Value::PrimitiveArray(h)) => *h, _ => return None };
    loader.arrays.borrow().get(h).and_then(|a| pick(a).cloned())
}
fn arr_byte(a: &TypeArrayOop) -> Option<&Vec<i8>> {
    if let TypeArrayOop::Byte(v) = a { Some(v) } else { None }
}
fn arr_f32(a: &TypeArrayOop) -> Option<&Vec<f32>> {
    if let TypeArrayOop::Float(v) = a { Some(v) } else { None }
}
fn arr_f64(a: &TypeArrayOop) -> Option<&Vec<f64>> {
    if let TypeArrayOop::Double(v) = a { Some(v) } else { None }
}

// ---- WPrinterJob field/method accessors (AwtPrintControl::get*/set*) ----

fn pj_hdc<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>, output: &mut dyn io::Write)
    -> io::Result<*mut c_void>
{
    Ok(job_i64(loader, job.control, &job.klass, b"getPrintDC", output)? as *mut c_void)
}
fn pj_set_hdc<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>, hdc: *mut c_void,
                  output: &mut dyn io::Write) -> io::Result<()> {
    job_void(loader, job.control, &job.klass, b"setPrintDC", b"(J)V",
             &[Value::Long(hdc as i64)], output)
}
fn pj_hdevmode<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>, output: &mut dyn io::Write)
    -> io::Result<*mut c_void>
{
    Ok(job_i64(loader, job.control, &job.klass, b"getPrintHDMode", output)? as *mut c_void)
}
fn pj_hdevnames<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>, output: &mut dyn io::Write)
    -> io::Result<*mut c_void>
{
    Ok(job_i64(loader, job.control, &job.klass, b"getPrintHDName", output)? as *mut c_void)
}
fn pj_set_hdevmode<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>, h: *mut c_void,
                       output: &mut dyn io::Write) -> io::Result<()> {
    job_void(loader, job.control, &job.klass, b"setPrintHDMode", b"(J)V",
             &[Value::Long(h as i64)], output)
}
fn pj_set_hdevnames<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>, h: *mut c_void,
                        output: &mut dyn io::Write) -> io::Result<()> {
    job_void(loader, job.control, &job.klass, b"setPrintHDName", b"(J)V",
             &[Value::Long(h as i64)], output)
}
fn pj_copies<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>, output: &mut dyn io::Write)
    -> io::Result<i32>
{
    job_i32(loader, job.control, &job.klass, b"getCopies", output)
}
fn pj_int_field(loader: &ClassLoader, job: &JobCtx, name: &[u8]) -> Option<i32> {
    read_i32_field(loader, job.handle, name)
}
fn pj_bool_field(loader: &ClassLoader, job: &JobCtx, name: &[u8]) -> bool {
    let objects = loader.borrow_objects();
    let Some(object) = objects.get(job.handle) else { return false };
    let Ok(slot) = object.klass.instanceField(name, b"Z") else { return false };
    matches!(object.fields.get(slot as usize), Some(Value::Int(v)) if *v != 0)
}

fn rgb(r: i32, g: i32, b: i32) -> u32 {
    ((r as u32 & 0xFF) << 16) | ((g as u32 & 0xFF) << 8) | (b as u32 & 0xFF)
}

// ---- DEVMODE locked-buffer helpers (copy-modify-writeback) ----

fn devmode_size(h: *mut c_void) -> usize {
    unsafe {
        let g = GlobalLock(h);
        if g.is_null() { return 220; }
        let extra = dm_u16(std::slice::from_raw_parts(g as *const u8, 220), OFF_DM_DRIVER_EXTRA) as usize;
        GlobalUnlock(h);
        220 + extra
    }
}

fn devmode_read(h: *mut c_void) -> Option<Vec<u8>> {
    if h.is_null() { return None; }
    unsafe {
        let g = GlobalLock(h);
        if g.is_null() { return None; }
        let size = devmode_size_locked(g);
        let mut v = vec![0u8; size];
        std::ptr::copy_nonoverlapping(g as *const u8, v.as_mut_ptr(), size);
        GlobalUnlock(h);
        Some(v)
    }
}
unsafe fn devmode_size_locked(g: *mut c_void) -> usize {
    let extra = dm_u16(std::slice::from_raw_parts(g as *const u8, 220), OFF_DM_DRIVER_EXTRA) as usize;
    220 + extra
}
fn devmode_write(h: *mut c_void, buf: &[u8]) {
    unsafe {
        let g = GlobalLock(h);
        if g.is_null() { return; }
        std::ptr::copy_nonoverlapping(buf.as_ptr(), g as *mut u8, buf.len());
        GlobalUnlock(h);
    }
}
fn devmode_u16(buf: &[u8], off: usize) -> u16 { dm_u16(buf, off) }
fn devmode_i16(buf: &[u8], off: usize) -> i16 { i16::from_le_bytes([buf[off], buf[off + 1]]) }
fn devmode_set_i16(buf: &mut [u8], off: usize, v: i16) {
    buf[off..off + 2].copy_from_slice(&v.to_le_bytes());
}

// ---- initPrinter / getDefaultPrinterDC / setPrintReqAttribute ----

/// initPrinter — create default-printer DC if none + setCapabilities.
fn init_printer<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>,
                    output: &mut dyn io::Write) -> io::Result<()> {
    let dc = pj_hdc(loader, job, output)?;
    if dc.is_null() {
        if let Some(new_dc) = get_default_printer_dc(loader, job, output)? {
            pj_set_hdc(loader, job, new_dc, output)?;
            set_capabilities(loader, job, new_dc as isize, output)?;
        }
    }
    Ok(())
}

/// setPrintReqAttribute — push mAtt* attributes into DEVMODE.
/// Returns 0 if quality changed (needs setCapabilities), 1 unchanged, -1 error.
fn set_print_req_attribute(loader: &ClassLoader, job: &JobCtx,
                           devmode: &mut [u8]) -> i32 {
    let fields = |n: &[u8]| pj_int_field(loader, job, n).unwrap_or(0);
    let x_res = fields(b"mAttXRes");
    let y_res = fields(b"mAttYRes");
    let quality = fields(b"mAttQuality");
    let print_color = fields(b"mAttChromaticity");
    let sides = fields(b"mAttSides");
    let collate = fields(b"mAttCollate");
    let driver_copies = pj_bool_field(loader, job, b"driverDoesMultipleCopies");
    let copies = if driver_copies { fields(b"mAttCopies") } else { 1 };
    let mediatray = fields(b"mAttMediaTray");
    let mediaszname = fields(b"mAttMediaSizeName");
    let mut ret = 1i32;

    if quality != 0 && quality < 0 {
        if quality != devmode_i16(devmode, OFF_DM_PRINT_QUALITY) as i32 {
            devmode_set_i16(devmode, OFF_DM_PRINT_QUALITY, quality as i16);
            dm_or_fields(devmode, DM_PRINTQUALITY);
            ret = 0;
        }
    } else {
        if x_res != 0 && x_res != devmode_i16(devmode, OFF_DM_PRINT_QUALITY) as i32 {
            devmode_set_i16(devmode, OFF_DM_PRINT_QUALITY, x_res as i16);
            dm_or_fields(devmode, DM_PRINTQUALITY);
        }
        if y_res != 0 && y_res != devmode_u16(devmode, OFF_DM_Y_RESOLUTION) as i32 {
            dm_set_u16(devmode, OFF_DM_Y_RESOLUTION, y_res as u16);
            dm_or_fields(devmode, DM_YRESOLUTION);
        }
    }
    if print_color != 0 && print_color != devmode_u16(devmode, OFF_DM_COLOR) as i32 {
        dm_set_u16(devmode, OFF_DM_COLOR, print_color as u16);
        dm_or_fields(devmode, DM_COLOR);
    }
    if sides != 0 && sides != devmode_u16(devmode, OFF_DM_DUPLEX) as i32 {
        dm_set_u16(devmode, OFF_DM_DUPLEX, sides as u16);
        dm_or_fields(devmode, DM_DUPLEX);
    }
    if collate != -1 && collate != devmode_u16(devmode, OFF_DM_COLLATE) as i32 {
        dm_set_u16(devmode, OFF_DM_COLLATE, collate as u16);
        dm_or_fields(devmode, DM_COLLATE);
    }
    if copies != 0 && copies != devmode_i16(devmode, OFF_DM_COPIES) as i32 {
        devmode_set_i16(devmode, OFF_DM_COPIES, copies as i16);
        dm_or_fields(devmode, DM_COPIES);
    }
    if mediatray != 0 && mediatray != devmode_i16(devmode, OFF_DM_DEFAULT_SOURCE) as i32 {
        devmode_set_i16(devmode, OFF_DM_DEFAULT_SOURCE, mediatray as i16);
        dm_or_fields(devmode, DM_DEFAULTSOURCE);
    }
    if mediaszname != 0 && mediaszname != devmode_u16(devmode, OFF_DM_PAPER_SIZE) as i32 {
        dm_set_u16(devmode, OFF_DM_PAPER_SIZE, mediaszname as u16);
        dm_or_fields(devmode, DM_PAPERSIZE);
    }
    ret
}

/// getDefaultPrinterDC — PrintDlg(PD_RETURNDEFAULT|PD_RETURNDC), copies fixup.
fn get_default_printer_dc<'a>(
    loader: &ClassLoader<'a>, job: &JobCtx<'a>, output: &mut dyn io::Write,
) -> io::Result<Option<*mut c_void>> {
    let mut pd = PrintDlg::new();
    pd.flags = PD_RETURNDEFAULT | PD_RETURNDC;
    unsafe {
        if PrintDlgW(&mut pd) == 0 {
            return Ok(None);
        }
    }
    let mut print_dc = pd.h_dc;

    // Driver copies support via DEVNAMES printer/port.
    let mut max_copies = 1i32;
    let n_copies = pj_copies(loader, job, output)?;
    if n_copies < 0 { return Ok(None); }
    let mut dev_will_do_copies = false;
    if !pd.h_dev_names.is_null() {
        let (printer, port) = devnames_printer_port(pd.h_dev_names);
        if !printer.is_empty() {
            let pw = wide(&String::from_utf16_lossy(&printer));
            let pw_port = wide(&String::from_utf16_lossy(&port));
            max_copies = unsafe {
                DeviceCapabilitiesW(pw.as_ptr(), pw_port.as_ptr(), DC_COPIES,
                                    std::ptr::null_mut(), std::ptr::null())
            };
            if max_copies > 1 { dev_will_do_copies = true; }
        }
        global_unlock(pd.h_dev_names);
    }

    if max_copies >= n_copies && !pd.h_dev_mode.is_null() {
        if let Some(mut dm) = devmode_read(pd.h_dev_mode) {
            if dm_u32(&dm, OFF_DM_FIELDS) & DM_COPIES != 0 && n_copies > 1 {
                devmode_set_i16(&mut dm, OFF_DM_COPIES, n_copies as i16);
                dm_or_fields(&mut dm, DM_COPIES);
                unsafe {
                    let tmp = ResetDC(print_dc, dm.as_ptr());
                    if !tmp.is_null() { print_dc = tmp; }
                }
            }
        }
        global_unlock(pd.h_dev_mode);
    }

    // Store DEVMODE/DEVNAMES on the job.
    if !pd.h_dev_mode.is_null() {
        pj_set_hdevmode(loader, job, pd.h_dev_mode, output)?;
    }
    if !pd.h_dev_names.is_null() {
        pj_set_hdevnames(loader, job, pd.h_dev_names, output)?;
    }
    set_bool_field(loader, job.handle, b"driverDoesMultipleCopies", dev_will_do_copies);
    set_bool_field(loader, job.handle, b"driverDoesCollation", false);
    set_bool_field(loader, job.handle, b"userRequestedCollation", false);
    Ok(Some(print_dc))
}

const DC_COPIES: i32 = 18;

/// GetPrinterPort — PRINTER_INFO_2 pPortName.
fn get_printer_port(printer: &[u16]) -> Option<Vec<u16>> {
    unsafe {
        let mut hp: *mut c_void = std::ptr::null_mut();
        if OpenPrinterW(printer.as_ptr(), &mut hp, std::ptr::null()) == 0 || hp.is_null() {
            return None;
        }
        let mut needed: u32 = 0;
        GetPrinterW(hp, 2, std::ptr::null_mut(), 0, &mut needed);
        let mut buf = vec![0u8; needed.max(256) as usize];
        let mut ret: u32 = 0;
        let ok = GetPrinterW(hp, 2, buf.as_mut_ptr(), needed, &mut ret) != 0;
        ClosePrinter(hp);
        if !ok { return None; }
        // PRINTER_INFO_2: pPortName @24
        let base = buf.as_ptr() as usize;
        if buf.len() < 32 { return None; }
        let p = u64::from_le_bytes(buf[24..32].try_into().unwrap()) as usize;
        buf_wstr(&buf, p, base).map(|s| wide(&s))
    }
}

/// VerifyDestination — DEVNAMES port "FILE:" handling.
/// Returns Some(destination_string) when the DC should print to `dest`,
/// None otherwise (DC may have been replaced).
fn verify_destination<'a>(
    loader: &ClassLoader<'a>, job: &JobCtx<'a>, output: &mut dyn io::Write,
) -> io::Result<Option<String>> {
    let print_dc = pj_hdc(loader, job, output)?;
    let h_dev_names = pj_hdevnames(loader, job, output)?;
    if h_dev_names.is_null() || print_dc.is_null() {
        return Ok(None);
    }
    let mut dest: Option<String> = None;
    unsafe {
        let g = GlobalLock(h_dev_names);
        if g.is_null() { return Ok(None); }
        let size = GlobalSize(h_dev_names);
        let buf = std::slice::from_raw_parts(g as *const u8, size);
        if buf.len() >= 6 {
            let wdev = u16::from_le_bytes([buf[0], buf[1]]) as usize;
            let wout = u16::from_le_bytes([buf[2], buf[3]]) as usize;
            let base = g as usize;
            let printer = buf_wstr(buf, wdev * 2, base).map(|s| wide(&s));
            let port = buf_wstr(buf, wout * 2, base).map(|s| wide(&s));
            if let (Some(printer_w), Some(port_w)) = (printer, port) {
                let port_s = String::from_utf16_lossy(
                    &port_w.iter().take_while(|&&c| c != 0).copied().collect::<Vec<_>>());
                if port_s == "FILE:" {
                    let mut def_port: Vec<u16> = Vec::new();
                    if let Some(pp) = get_printer_port(&printer_w) {
                        def_port = pp;
                    }
                    let def_s = String::from_utf16_lossy(
                        &def_port.iter().take_while(|&&c| c != 0).copied().collect::<Vec<_>>());
                    if def_s != "FILE:" {
                        let trimmed: Vec<u16> = def_port.iter()
                            .take_while(|&&c| c != 0).copied().collect();
                        if let Some(&last) = trimmed.last() {
                            if last == ':' as u16 {
                                dest = Some(def_s);
                            } else {
                                // New DC for the real port.
                                let spool = wide_static("WINSPOOL");
                                let new_dc = CreateDCW(spool.as_ptr(), printer_w.as_ptr(),
                                                       std::ptr::null(), std::ptr::null());
                                pj_set_hdc(loader, job, new_dc, output)?;
                                DeleteDC(print_dc);
                            }
                        }
                    }
                }
            }
        }
        GlobalUnlock(h_dev_names);
    }
    Ok(dest)
}

/// set_printer_device — DEVMODE via DocumentProperties DM_OUT_BUFFER + DEVNAMES.
fn set_printer_device(printer_name: &[u16]) -> Option<(*mut c_void, *mut c_void)> {
    unsafe {
        let mut hp: *mut c_void = std::ptr::null_mut();
        if OpenPrinterW(printer_name.as_ptr(), &mut hp, std::ptr::null()) == 0 || hp.is_null() {
            return None;
        }
        let result = (|| -> Option<(*mut c_void, *mut c_void)> {
            // PRINTER_INFO_2 for pDevMode/pDriverName/pPrinterName/pPortName.
            let mut needed: u32 = 0;
            GetPrinterW(hp, 2, std::ptr::null_mut(), 0, &mut needed);
            let mut buf = vec![0u8; needed.max(256) as usize];
            let mut ret: u32 = 0;
            if GetPrinterW(hp, 2, buf.as_mut_ptr(), needed, &mut ret) == 0 {
                return None;
            }
            let base = buf.as_ptr() as usize;
            let str_at = |off: usize| -> Vec<u16> {
                if off + 8 > buf.len() { return Vec::new(); }
                let p = u64::from_le_bytes(buf[off..off + 8].try_into().unwrap()) as usize;
                buf_wstr(&buf, p, base).map(|s| wide(&s)).unwrap_or_default()
            };
            // PRINTER_INFO_2 offsets (x64): pPrinterName@8, pPortName@24,
            // pDriverName@32, pDevMode@56
            let driver = str_at(32);
            let printer = str_at(8);
            let port = str_at(24);
            let devmode_src = u64::from_le_bytes(buf[56..64].try_into().unwrap()) as usize;

            // DEVMODE: copy from PRINTER_INFO_2 or DocumentProperties DM_OUT_BUFFER.
            let h_devmode: *mut c_void;
            if devmode_src != 0 && devmode_src >= base && devmode_src + 220 <= base + buf.len() {
                let off = devmode_src - base;
                let extra = dm_u16(&buf, off + OFF_DM_DRIVER_EXTRA) as usize;
                let size = 220 + extra;
                let h = GlobalAlloc(GHND, size);
                if h.is_null() { return None; }
                let dst = GlobalLock(h) as *mut u8;
                if dst.is_null() { GlobalFree(h); return None; }
                std::ptr::copy_nonoverlapping(buf.as_ptr().add(off), dst, size);
                GlobalUnlock(h);
                h_devmode = h;
            } else {
                let needed2 = DocumentPropertiesW(std::ptr::null_mut(), hp,
                                                printer_name.as_ptr(),
                                                std::ptr::null_mut(),
                                                std::ptr::null(), 0);
                if needed2 <= 0 { return None; }
                let h = GlobalAlloc(GHND, needed2 as usize);
                if h.is_null() { return None; }
                let dst = GlobalLock(h) as *mut u8;
                if dst.is_null() { GlobalFree(h); return None; }
                let r = DocumentPropertiesW(std::ptr::null_mut(), hp, printer_name.as_ptr(),
                                            dst, std::ptr::null(), DM_OUT_BUFFER);
                GlobalUnlock(h);
                if r != IDOK { GlobalFree(h); return None; }
                h_devmode = h;
            }

            // DEVNAMES: 4 WORD header (3 offsets + wDefault) + strings.
            // Offsets are in WCHARs from struct start; strings at byte 8.
            let drv_n = driver.iter().position(|&c| c == 0).unwrap_or(driver.len());
            let prt_n = printer.iter().position(|&c| c == 0).unwrap_or(printer.len());
            let por_n = port.iter().position(|&c| c == 0).unwrap_or(port.len());
            let dev_size = 8 + (drv_n + prt_n + por_n + 3) * 2;
            let h_devnames = GlobalAlloc(GHND, dev_size);
            if h_devnames.is_null() { GlobalFree(h_devmode); return None; }
            let dst = GlobalLock(h_devnames) as *mut u8;
            if dst.is_null() { GlobalFree(h_devnames); GlobalFree(h_devmode); return None; }
            unsafe {
                *(dst as *mut u16) = 4; // wDriverOffset = sizeof(DEVNAMES)/2
                *(dst.add(2) as *mut u16) = (4 + drv_n + 1) as u16; // wDeviceOffset
                *(dst.add(4) as *mut u16) = (4 + drv_n + 1 + prt_n + 1) as u16; // wOutputOffset
                *(dst.add(6) as *mut u16) = 0; // wDefault
                let mut p = dst.add(8);
                for s in [&driver[..drv_n], &printer[..prt_n], &port[..por_n]] {
                    for &c in s {
                        *(p as *mut u16) = c;
                        p = p.add(2);
                    }
                    *(p as *mut u16) = 0;
                    p = p.add(2);
                }
            }
            GlobalUnlock(h_devnames);
            Some((h_devmode, h_devnames))
        })();
        ClosePrinter(hp);
        result
    }
}

// ---- Document lifecycle ----

/// _startDoc(dest, jobName) → bool
fn start_doc<'a>(
    loader: &ClassLoader<'a>, job: &JobCtx<'a>,
    args: &[Value<'a>], output: &mut dyn io::Write,
) -> io::Result<bool> {
    // destination: explicit dest or VerifyDestination
    let mut destination_owned: Option<String> = None;
    let dest_arg = args.get(0).copied().unwrap_or(Value::Null);
    let dest_str = java_string(loader, Some(&dest_arg));
    let destination: Option<String> = if let Some(d) = dest_str {
        Some(d)
    } else {
        verify_destination(loader, job, output)?
    };
    destination_owned = destination.clone();

    let doc_name = java_string(loader, args.get(1))
        .unwrap_or_else(|| "Java Printing".to_string());

    init_printer(loader, job, output)?;

    let print_dc = pj_hdc(loader, job, output)?;
    let mut err: u32 = 0;
    if !print_dc.is_null() {
        // Portrait-forced DEVMODE + attribute push.
        let h_dev_mode = pj_hdevmode(loader, job, output)?;
        if !h_dev_mode.is_null() {
            if let Some(mut dm) = devmode_read(h_dev_mode) {
                dm_or_fields(&mut dm, DM_ORIENTATION);
                devmode_set_i16(&mut dm, OFF_DM_ORIENTATION, DMORIENT_PORTRAIT as i16);
                let ret = set_print_req_attribute(loader, job, &mut dm);
                unsafe {
                    ResetDC(print_dc, dm.as_ptr());
                }
                if ret == 0 {
                    set_capabilities(loader, job, print_dc as isize, output)?;
                } else if ret < 0 {
                    return Ok(false);
                }
            }
            global_unlock(h_dev_mode);
        }

        let doc_w = wide(&doc_name);
        let out_w = destination_owned.as_ref().map(|d| wide(d));
        let mut di = DocInfoW {
            cb_size: std::mem::size_of::<DocInfoW>() as u32,
            _pad: 0,
            lpsz_doc_name: doc_w.as_ptr(),
            lpsz_output: out_w.as_ref().map_or(std::ptr::null(), |o| o.as_ptr()),
            lpsz_datatype: std::ptr::null(),
            fw_type: 0,
            _pad2: 0,
        };
        let r = unsafe { StartDocW(print_dc, &di) };
        err = if r <= 0 { get_last_error() } else { 0 };
        let _ = &mut di;
    } else {
        // No printer → PrinterException("No printer found.")
        return Err(printer_exception(loader, "No printer found."));
    }

    if err != 0 && err != ERROR_CANCELLED {
        return Err(printer_exception_code(loader, err));
    }
    Ok(err != ERROR_CANCELLED)
}

unsafe extern "system" {
    fn GetLastError() -> u32;
    fn FormatMessageW(flags: u32, src: *const c_void, msg: u32, lang: u32,
                      buf: *mut u16, size: u32, args: *const c_void) -> u32;
}

fn printer_exception<'a>(loader: &ClassLoader<'a>, message: &str) -> io::Error {
    super::nioFileNatives::throw_java(loader, b"sun/print/PrinterException", message)
}

/// throwPrinterException — FormatMessage description of a Win32 error.
fn printer_exception_code<'a>(loader: &ClassLoader<'a>, code: u32) -> io::Error {
    let mut buf = [0u16; 256];
    let n = unsafe {
        // FORMAT_MESSAGE_FROM_SYSTEM=0x1000, IGNORE_INSERTS=0x200, ALLOCATE_BUFFER off
        FormatMessageW(0x1000 | 0x0200, std::ptr::null(), code, 0,
                       buf.as_mut_ptr(), buf.len() as u32, std::ptr::null())
    };
    let detail = if n > 0 {
        String::from_utf16_lossy(&buf[..n as usize].iter()
            .take_while(|&&c| c != 0).copied().collect::<Vec<_>>())
    } else {
        String::new()
    };
    let msg = if detail.is_empty() {
        format!("Error {}", code)
    } else {
        format!("Error {}: {}", code, detail.trim())
    };
    printer_exception(loader, &msg)
}

fn get_last_error() -> u32 { unsafe { GetLastError() } }

/// endDoc — EndDoc + clear print DC.
fn end_doc<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>,
               output: &mut dyn io::Write) -> io::Result<()> {
    let dc = pj_hdc(loader, job, output)?;
    if !dc.is_null() {
        unsafe { EndDoc(dc) };
        pj_set_hdc(loader, job, std::ptr::null_mut(), output)?;
    }
    Ok(())
}

/// abortDoc — AbortDoc on the print DC.
fn abort_doc<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>,
                 output: &mut dyn io::Write) -> io::Result<()> {
    let dc = pj_hdc(loader, job, output)?;
    if !dc.is_null() {
        unsafe { AbortDoc(dc) };
    }
    Ok(())
}

/// DeletePrintDC — restore stock objects then DeleteDC.
fn delete_print_dc(dc: *mut c_void) {
    if dc.is_null() { return; }
    unsafe {
        let brush = SelectObject(dc, GetStockObject(BLACK_BRUSH));
        if !brush.is_null() { DeleteObject(brush); }
        let pen = SelectObject(dc, GetStockObject(BLACK_PEN));
        if !pen.is_null() { DeleteObject(pen); }
        let font = SelectObject(dc, GetStockObject(SYSTEM_FONT));
        if !font.is_null() { DeleteObject(font); }
        DeleteDC(dc);
    }
}

/// deleteDC(dc, devmode, devnames) — static native.
fn delete_dc(_cls_args: &[Value], args: &[Value]) {
    let dc = arg_i64(args.get(0)) as *mut c_void;
    let devmode = arg_i64(args.get(1)) as *mut c_void;
    let devnames = arg_i64(args.get(2)) as *mut c_void;
    delete_print_dc(dc);
    if !devmode.is_null() { unsafe { GlobalFree(devmode) }; }
    if !devnames.is_null() { unsafe { GlobalFree(devnames) }; }
}

/// deviceStartPage(format, painter, index, pageChanged)
fn device_start_page<'a>(
    loader: &ClassLoader<'a>, job: &JobCtx<'a>,
    args: &[Value<'a>], output: &mut dyn io::Write,
) -> io::Result<()> {
    let dc = pj_hdc(loader, job, output)?;
    if dc.is_null() { return Ok(()); }
    let h_dev_mode = pj_hdevmode(loader, job, output)?;
    let h_dev_names = pj_hdevnames(loader, job, output)?;
    let mut dm_paper_size = read_i32_field(loader, job.handle, b"mPrintPaperSize")
        .map(|v| v as u16).unwrap_or(0);

    let page_changed = arg_bool(args.get(3));
    if !h_dev_mode.is_null() && !h_dev_names.is_null() && page_changed {
        let format = arg_obj(args.get(0));
        if let Some(fmt) = format {
            if let Some(paper) = page_get_paper(loader, fmt, output)? {
                let pv = paper_get_values(loader, paper, output)?;
                let (nw, nh, out_ps) = match_paper_size(
                    dc, h_dev_mode, h_dev_names, pv.width, pv.height, dm_paper_size);
                let _ = (nw, nh);
                dm_paper_size = out_ps;
                unsafe {
                    let g = GlobalLock(h_dev_mode);
                    if !g.is_null() {
                        let buf = std::slice::from_raw_parts_mut(g as *mut u8, 220);
                        let mut retval: i32 = 0;
                        if dm_paper_size == 0 {
                            dm_or_fields(buf, DM_PAPERLENGTH | DM_PAPERWIDTH | DM_PAPERSIZE);
                            dm_set_u16(buf, OFF_DM_PAPER_SIZE, DMPAPER_USER);
                            let pw = convert_from_points(pv.width, MM_LOMETRIC) as i16;
                            let pl = convert_from_points(pv.height, MM_LOMETRIC) as i16;
                            dm_set_u16(buf, OFF_DM_PAPER_WIDTH, pw as u16);
                            dm_set_u16(buf, OFF_DM_PAPER_LENGTH, pl as u16);

                            // Sync via DocumentProperties (some drivers need it).
                            let mut printer_name: Vec<u16> = Vec::new();
                            let ng = GlobalLock(h_dev_names);
                            if !ng.is_null() {
                                let nsize = GlobalSize(h_dev_names);
                                let nbuf = std::slice::from_raw_parts(ng as *const u8, nsize);
                                if nbuf.len() >= 4 {
                                    let wdev = u16::from_le_bytes([nbuf[0], nbuf[1]]) as usize;
                                    if let Some(s) = buf_wstr(nbuf, wdev * 2, ng as usize) {
                                        printer_name = wide(&s);
                                    }
                                }
                                GlobalUnlock(h_dev_names);
                            }
                            if !printer_name.is_empty() {
                                let mut hp: *mut c_void = std::ptr::null_mut();
                                if OpenPrinterW(printer_name.as_ptr(), &mut hp,
                                                std::ptr::null()) != 0 && !hp.is_null() {
                                    let dm_copy = buf.to_vec();
                                    let r = DocumentPropertiesW(
                                        std::ptr::null_mut(), hp, printer_name.as_ptr(),
                                        buf.as_mut_ptr() as *mut u8, dm_copy.as_ptr(),
                                        DM_IN_BUFFER | DM_OUT_BUFFER);
                                    retval = r;
                                    ClosePrinter(hp);
                                }
                            }
                            unsafe { ResetDC(dc, buf.as_ptr()) };
                        }
                        if retval < 0 {
                            GlobalUnlock(h_dev_mode);
                            return Ok(());
                        }
                        GlobalUnlock(h_dev_mode);
                    }
                }
            }
        }
    }
    unsafe { StartPage(dc) };
    unsafe {
        SetTextAlign(dc, TA_LEFT | TA_BASELINE);
        SetBkMode(dc, TRANSPARENT);
    }
    Ok(())
}

/// deviceEndPage(format, painter, index)
fn device_end_page<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>,
                       output: &mut dyn io::Write) -> io::Result<()> {
    let dc = pj_hdc(loader, job, output)?;
    if !dc.is_null() {
        unsafe { EndPage(dc) };
    }
    Ok(())
}

// ---- printBand / DIB helpers ----


/// Line is "white" iff every byte == 0xFF.
fn line_all_white(img: &[u8], off: isize, stride: usize) -> bool {
    if off < 0 { return false; }
    let o = off as usize;
    if o >= img.len() { return false; }
    let end = (o + stride).min(img.len());
    img[o..end].iter().all(|&b| b == 0xFF)
}
fn line_has_nonwhite(img: &[u8], off: isize, stride: usize) -> bool {
    if off < 0 || off as usize >= img.len() { return false; }
    let o = off as usize;
    let end = (o + stride).min(img.len());
    img[o..end].iter().any(|&b| b != 0xFF)
}

/// findNonWhite port — returns (line_offset, lines_skipped).
fn find_non_white(img: &[u8], mut sy: i64, height: i64,
                  stride: i64, start_off: i64) -> Option<(i64, i64)> {
    let abs = stride.unsigned_abs() as usize;
    let mut num_lines = 0i64;
    let mut off = start_off;
    while sy < height {
        if off >= 0 && line_has_nonwhite(img, off as isize, abs) {
            return Some((off, num_lines));
        }
        num_lines += 1;
        sy += 1;
        off += stride;
    }
    None
}

/// findWhite port — returns (last_nonwhite_off, num_nonwhite_lines).
fn find_white(img: &[u8], mut sy: i64, height: i64,
              stride: i64, start_off: i64) -> (i64, i64) {
    let abs = stride.unsigned_abs() as usize;
    sy += 1;
    let mut num_lines = 1i64;
    let mut off = start_off;
    let mut found: Option<i64> = None;
    while sy < height {
        off += stride; // startLine += stride (first body step)
        if off >= 0 && line_all_white(img, off as isize, abs) {
            found = Some(off - stride);
            break;
        }
        num_lines += 1;
        sy += 1;
    }
    match found {
        Some(f) => (f, num_lines),
        None => (off, num_lines),
    }
}

/// Build a 40-byte BITMAPINFOHEADER (+ optional palette) buffer.
fn bitmap_info(width: i32, height: i32, bit_count: u16, colors: &[u8]) -> Vec<u8> {
    let mut v = vec![0u8; 40 + colors.len()];
    v[0..4].copy_from_slice(&(40u32).to_le_bytes());      // biSize
    v[4..8].copy_from_slice(&width.to_le_bytes());       // biWidth
    v[8..12].copy_from_slice(&height.to_le_bytes());     // biHeight
    v[12..14].copy_from_slice(&1u16.to_le_bytes());      // biPlanes
    v[14..16].copy_from_slice(&bit_count.to_le_bytes()); // biBitCount
    v[16..20].copy_from_slice(&0u32.to_le_bytes());      // biCompression BI_RGB
    v[40..].copy_from_slice(colors);
    v
}

/// bitsToDevice — SetDIBitsToDevice for a (possibly copied) 24bpp DIB.
fn bits_to_device(dc: *mut c_void, img_off: usize, img: &[u8],
                  width: i64, height: i64, dest_x: i64, dest_y: i64) -> i32 {
    if dc.is_null() || height == 0 || img_off >= img.len() { return 0; }
    let h = height.unsigned_abs() as u32;
    let bmi = bitmap_info(width as i32, height as i32, 24, &[]);
    let stride = width * 3;
    let need = (stride * height as i64) as usize;
    let avail = img.len().saturating_sub(img_off);
    let take = need.min(avail);
    let bits = &img[img_off..img_off + take];
    unsafe {
        let r = SetDIBitsToDevice(dc, dest_x as i32, dest_y as i32,
                                  width as i32, height as i32,
                                  0, 0, 0, h, bits.as_ptr(), bmi.as_ptr(),
                                  DIB_RGB_COLORS);
        if r == 0 {
            // Retry with a private copy (some drivers reject shared mem).
            let mut copy = bits.to_vec();
            copy.resize(need, 0);
            return SetDIBitsToDevice(dc, dest_x as i32, dest_y as i32,
                                     width as i32, height as i32,
                                     0, 0, 0, h, copy.as_ptr(), bmi.as_ptr(),
                                     DIB_RGB_COLORS);
        }
        r
    }
}

/// doPrintBand — skip all-white bands, blit non-white runs bottom-up.
fn do_print_band(dc: *mut c_void, img: &[u8], x: i64, y: i64,
                 width: i64, height: i64) {
    if dc.is_null() || img.is_empty() || width <= 0 || height <= 0 { return; }
    let stride = width * 3; // J2DRasterBPP * width
    // startImage = image + stride*(height-1); scan stride negated.
    let mut start_y = 0i64;
    let start_off = stride * (height - 1);
    let neg_stride = -stride;
    let mut cur = start_off;
    loop {
        let Some((found, n1)) = find_non_white(img, start_y, height, neg_stride, cur) else {
            break;
        };
        start_y += n1;
        let (end_off, n2) = find_white(img, start_y, height, neg_stride, found);
        // bitsToDevice(endImage, x, y+startY, width, numLines)
        let off = end_off.max(0) as usize;
        bits_to_device(dc, off, img, width, n2, x, y + start_y);
        cur = end_off + neg_stride;
        start_y += n2;
        if !(start_y < height) || cur < 0 { break; }
    }
}

/// printBand(data, x, y, width, height)
fn print_band<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>,
                  args: &[Value<'a>], output: &mut dyn io::Write) -> io::Result<()> {
    let dc = pj_hdc(loader, job, output)?;
    if dc.is_null() { return Ok(()); }
    let img = prim_vec(loader, args.get(0), arr_byte)
        .map(|v| v.into_iter().map(|b| b as u8).collect::<Vec<u8>>())
        .unwrap_or_default();
    do_print_band(dc, &img, arg_i64(args.get(1)), arg_i64(args.get(2)),
                  arg_i64(args.get(3)), arg_i64(args.get(4)));
    Ok(())
}

// ---- Path / transform / GDI-object natives (printDC is arg0 jlong) ----

fn dc_arg(args: &[Value]) -> *mut c_void { arg_i64(args.get(0)) as *mut c_void }

fn begin_path(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a); if !dc.is_null() { unsafe { BeginPath(dc) }; } Ok(())
}
fn end_path(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a); if !dc.is_null() { unsafe { EndPath(dc) }; } Ok(())
}
fn close_figure(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a); if !dc.is_null() { unsafe { CloseFigure(dc) }; } Ok(())
}
fn fill_path(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a); if !dc.is_null() { unsafe { FillPath(dc) }; } Ok(())
}
fn select_clip_path(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a); if !dc.is_null() { unsafe { SelectClipPath(dc, RGN_COPY) }; } Ok(())
}
fn set_poly_fill_mode(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a); if !dc.is_null() { unsafe { SetPolyFillMode(dc, arg_i32(a.get(1))) }; } Ok(())
}
fn line_to(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a);
    if !dc.is_null() { unsafe { LineTo(dc, round_to_long(arg_f32(a.get(1))), round_to_long(arg_f32(a.get(2)))) }; }
    Ok(())
}
fn move_to(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a);
    if !dc.is_null() { unsafe { MoveToEx(dc, round_to_long(arg_f32(a.get(1))), round_to_long(arg_f32(a.get(2))), std::ptr::null_mut()) }; }
    Ok(())
}
fn poly_bezier_to(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a);
    if dc.is_null() { return Ok(()); }
    let pts = [
        PointI { x: round_to_long(arg_f32(a.get(1))), y: round_to_long(arg_f32(a.get(2))) },
        PointI { x: round_to_long(arg_f32(a.get(3))), y: round_to_long(arg_f32(a.get(4))) },
        PointI { x: round_to_long(arg_f32(a.get(5))), y: round_to_long(arg_f32(a.get(6))) },
    ];
    unsafe { PolyBezierTo(dc, pts.as_ptr(), 3) };
    Ok(())
}
fn set_graphics_mode(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a); if !dc.is_null() { unsafe { SetGraphicsMode(dc, arg_i32(a.get(1))) }; } Ok(())
}
fn set_advanced_graphics_mode(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<i32> {
    let dc = dc_arg(a);
    Ok(if dc.is_null() { 0 } else { unsafe { SetGraphicsMode(dc, GM_ADVANCED) } })
}
fn scale_dc(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a);
    if dc.is_null() { return Ok(()); }
    let xf = Xform {
        e_m11: arg_f64(a.get(1)) as f32, e_m12: 0.0,
        e_m21: 0.0, e_m22: arg_f64(a.get(2)) as f32,
        e_dx: 0.0, e_dy: 0.0,
    };
    unsafe { ModifyWorldTransform(dc, &xf, MWT_RIGHTMULTIPLY) };
    Ok(())
}
fn get_world_transform<'a>(loader: &ClassLoader<'a>, _j: &JobCtx<'a>,
                           a: &[Value<'a>], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a);
    let arr = a.get(1).copied().unwrap_or(Value::Null);
    if dc.is_null() { return Ok(()); }
    let mut xf = Xform::default();
    unsafe { GetWorldTransform(dc, &mut xf) };
    let elems = [xf.e_m11 as f64, xf.e_m12 as f64, xf.e_m21 as f64,
                 xf.e_m22 as f64, xf.e_dx as f64, xf.e_dy as f64];
    // Write back into the double[] — clone, modify, store.
    if let Some(Value::PrimitiveArray(h)) = Some(arr) {
        let mut arrays = loader.arrays.borrow_mut();
        if let Some(TypeArrayOop::Double(v)) = arrays.get_mut(h) {
            for (i, e) in elems.iter().enumerate() { if i < v.len() { v[i] = *e; } }
        }
    }
    Ok(())
}
fn set_world_transform<'a>(loader: &ClassLoader<'a>, _j: &JobCtx<'a>,
                           a: &[Value<'a>], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a);
    if dc.is_null() { return Ok(()); }
    let mut elems = [0f64; 6];
    if let Some(Value::PrimitiveArray(h)) = a.get(1).copied() {
        let arrays = loader.arrays.borrow();
        if let Some(TypeArrayOop::Double(v)) = arrays.get(h) {
            for i in 0..6 { if i < v.len() { elems[i] = v[i]; } }
        }
    }
    let xf = Xform {
        e_m11: elems[0] as f32, e_m12: elems[1] as f32,
        e_m21: elems[2] as f32, e_m22: elems[3] as f32,
        e_dx: elems[4] as f32, e_dy: elems[5] as f32,
    };
    unsafe { SetWorldTransform(dc, &xf) };
    Ok(())
}

fn select_solid_brush(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a);
    if dc.is_null() { return Ok(()); }
    let brush = unsafe { CreateSolidBrush(rgb(arg_i32(a.get(1)), arg_i32(a.get(2)), arg_i32(a.get(3)))) };
    let old = unsafe { SelectObject(dc, brush) };
    unsafe { DeleteObject(old) };
    Ok(())
}
fn get_pen_pos(dc: *mut c_void) -> (i32, i32) {
    let mut pt = PointI::default();
    unsafe { GetCurrentPositionEx(dc, &mut pt) };
    (pt.x, pt.y)
}
fn get_pen_x(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<i32> {
    let dc = dc_arg(a);
    Ok(if dc.is_null() { 0 } else { get_pen_pos(dc).0 })
}
fn get_pen_y(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<i32> {
    let dc = dc_arg(a);
    Ok(if dc.is_null() { 0 } else { get_pen_pos(dc).1 })
}
fn frame_rect(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a);
    if dc.is_null() { return Ok(()); }
    let x = arg_f32(a.get(1)); let y = arg_f32(a.get(2));
    let w = arg_f32(a.get(3)); let h = arg_f32(a.get(4));
    let pts = [
        PointI { x: round_to_long(x), y: round_to_long(y) },
        PointI { x: round_to_long(x + w), y: round_to_long(y) },
        PointI { x: round_to_long(x + w), y: round_to_long(y + h) },
        PointI { x: round_to_long(x), y: round_to_long(y + h) },
        PointI { x: round_to_long(x), y: round_to_long(y) },
    ];
    unsafe { Polyline(dc, pts.as_ptr(), 5) };
    Ok(())
}
fn fill_rect(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a);
    if dc.is_null() { return Ok(()); }
    let x = arg_f32(a.get(1)); let y = arg_f32(a.get(2));
    let w = arg_f32(a.get(3)); let h = arg_f32(a.get(4));
    let rect = RectI {
        left: round_to_long(x), top: round_to_long(y),
        right: round_to_long(x + w), bottom: round_to_long(y + h),
    };
    let brush = unsafe { CreateSolidBrush(rgb(arg_i32(a.get(5)), arg_i32(a.get(6)), arg_i32(a.get(7)))) };
    if !brush.is_null() {
        unsafe { FillRect(dc, &rect, brush) };
        unsafe { DeleteObject(brush) };
    }
    Ok(())
}
fn select_pen(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a);
    if dc.is_null() { return Ok(()); }
    let pen = unsafe {
        CreatePen(PS_SOLID, round_to_long(arg_f32(a.get(1))),
                  rgb(arg_i32(a.get(2)), arg_i32(a.get(3)), arg_i32(a.get(4))))
    };
    if !pen.is_null() {
        let old = unsafe { SelectObject(dc, pen) };
        if !old.is_null() { unsafe { DeleteObject(old) }; }
    }
    Ok(())
}
fn select_style_pen(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<bool> {
    let dc = dc_arg(a);
    if dc.is_null() { return Ok(false); }
    let cap = arg_i64(a.get(1)) as u32;
    let join = arg_i64(a.get(2)) as u32;
    let lb = LogBrush {
        lb_style: PS_SOLID,
        lb_color: rgb(arg_i32(a.get(4)), arg_i32(a.get(5)), arg_i32(a.get(6))),
        lb_hatch: 0,
    };
    let pen = unsafe {
        ExtCreatePen(PS_GEOMETRIC | PS_SOLID | cap | join,
                     round_to_long(arg_f32(a.get(3))) as u32, &lb, 0, std::ptr::null())
    };
    if !pen.is_null() {
        let old = unsafe { SelectObject(dc, pen) };
        if !old.is_null() { unsafe { DeleteObject(old) }; }
    }
    Ok(true)
}
fn set_text_color(_l: &ClassLoader, _j: &JobCtx, a: &[Value], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a);
    if !dc.is_null() {
        unsafe { SetTextColor(dc, rgb(arg_i32(a.get(1)), arg_i32(a.get(2)), arg_i32(a.get(3)))) };
    }
    Ok(())
}

// ---- Fonts ----

thread_local! {
    static FONT_MATCH: RefCell<Option<LogFontW>> = const { RefCell::new(None) };
}

unsafe extern "system" fn font_enum_proc(
    logfont: *const u8, _ntme: *const u8, _font_type: i32, _lparam: isize,
) -> i32 {
    // ENUMLOGFONTEXW.elfLogFont is the first member → LOGFONTW at offset 0.
    let lf = &*(logfont as *const LogFontW);
    FONT_MATCH.with(|c| *c.borrow_mut() = Some(*lf));
    0 // stop enumeration
}

fn embolden(w: i32) -> i32 {
    if w < FW_BOLD { FW_BOLD } else { (w + EMBOLDEN_WEIGHT).min(MAX_FONT_WEIGHT) }
}

/// jFontToWFontW — EnumFontFamiliesEx match + CreateFontIndirect.
fn jfont_to_wfont(dc: *mut c_void, font_name: &str, font_size: f32,
                  is_bold: bool, is_italic: bool, rotation: i32,
                  aw_scale: f32) -> bool {
    unsafe {
        let mut matched = LogFontW::default();
        let name_w = wide(font_name);
        // strip trailing NUL for length check
        let name_len = name_w.iter().position(|&c| c == 0).unwrap_or(name_w.len());
        let mut found = false;
        if name_len < 32 {
            let mut lf = LogFontW::default();
            lf.lf_face_name[..name_len].copy_from_slice(&name_w[..name_len]);
            lf.lf_char_set = DEFAULT_CHARSET;
            lf.lf_pitch_and_family = 0;
            FONT_MATCH.with(|c| *c.borrow_mut() = None);
            let r = EnumFontFamiliesExW(dc, &lf, font_enum_proc, 0, 0);
            if r == 0 {
                if let Some(m) = FONT_MATCH.with(|c| c.borrow().clone()) {
                    matched = m;
                    found = true;
                }
            }
        }
        if !found { return false; }

        matched.lf_height = -round_to_long(font_size);
        matched.lf_width = 0;
        matched.lf_escapement = rotation;
        matched.lf_orientation = rotation;
        matched.lf_underline = 0;
        matched.lf_strike_out = 0;
        matched.lf_weight = if is_bold { embolden(matched.lf_weight) } else { FW_REGULAR };
        matched.lf_italic = if is_italic { 0xFF } else { 0 };

        let font = CreateFontIndirectW(&matched);
        if font.is_null() { return false; }
        let old = SelectObject(dc, font);
        if old.is_null() {
            DeleteObject(font);
            return false;
        }
        DeleteObject(old);

        if aw_scale != 1.0 {
            let mut tm = TextMetricW {
                tm_height: 0, tm_ascent: 0, tm_descent: 0, tm_internal_leading: 0,
                tm_external_leading: 0, tm_ave_char_width: 0, tm_max_char_width: 0,
                tm_weight: 0, tm_overhang: 0, tm_digitized_ascender: 0,
                tm_digitized_descender: 0, tm_first_char: 0, tm_last_char: 0,
                tm_default_char: 0, tm_break_char: 0,
                tm_italic: 0, tm_underlined: 0, tm_struck_out: 0,
                tm_pitch_and_family: 0, tm_char_set: 0,
            };
            GetTextMetricsW(dc, &mut tm);
            matched.lf_width = (tm.tm_ave_char_width as f64 * aw_scale as f64).abs() as i32;
            let font2 = CreateFontIndirectW(&matched);
            if font2.is_null() { return false; }
            let old2 = SelectObject(dc, font2);
            if old2.is_null() {
                DeleteObject(font2);
                return false;
            } else {
                DeleteObject(old2);
                return true;
            }
        }
        true
    }
}

/// setFont(printDC, familyName, fontSize, bold, italic, rotation, awScale) → bool
fn set_font<'a>(loader: &ClassLoader<'a>, _j: &JobCtx<'a>,
                a: &[Value<'a>], _o: &mut dyn io::Write) -> io::Result<bool> {
    let dc = dc_arg(a);
    if dc.is_null() { return Ok(false); }
    let name = java_string(loader, a.get(1)).unwrap_or_default();
    Ok(jfont_to_wfont(dc, &name, arg_f32(a.get(2)), arg_bool(a.get(3)),
                      arg_bool(a.get(4)), arg_i32(a.get(5)), arg_f32(a.get(6))))
}

/// getGDIAdvance(printDC, text) → int
fn get_gdi_advance<'a>(loader: &ClassLoader<'a>, _j: &JobCtx<'a>,
                       a: &[Value<'a>], _o: &mut dyn io::Write) -> io::Result<i32> {
    let dc = dc_arg(a);
    if dc.is_null() { return Ok(0); }
    let Some(text) = java_string(loader, a.get(1)) else { return Ok(0) };
    let w = wide(&text);
    let mut size = SizeI::default();
    let ok = unsafe {
        GetTextExtentPoint32W(dc, w.as_ptr(), w.len() as i32 - 1, &mut size)
    };
    Ok(if ok != 0 { size.cx } else { 0 })
}

/// textOut(printDC, text, strLen, glyphCodes, x, y, positions)
fn text_out<'a>(loader: &ClassLoader<'a>, _j: &JobCtx<'a>,
                a: &[Value<'a>], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a);
    if dc.is_null() { return Ok(()); }
    let str_len = arg_i32(a.get(2));
    let glyph_codes = arg_bool(a.get(3));
    let x = arg_f32(a.get(4));
    let y = arg_f32(a.get(5));
    let Some(text) = java_string(loader, a.get(1)) else { return Ok(()) };
    let w_text = wide(&text);
    let pos_x = round_to_long(x);
    let pos_y = round_to_long(y);
    let mut flags = if glyph_codes { ETO_GLYPH_INDEX } else { 0 };

    // positions: float[] of (x,y) pairs per glyph.
    let glyph_pos = prim_vec(loader, a.get(6), arr_f32);
    let mut x_adv: Vec<i32> = Vec::new();
    let mut xy_adv: Vec<i32> = Vec::new();
    let mut use_y = false;
    if let Some(gp) = &glyph_pos {
        if str_len > 0 && gp.len() >= str_len as usize * 2 {
            x_adv = vec![0i32; str_len as usize];
            xy_adv = vec![0i32; str_len as usize * 2];
            let mut last_x = gp[0];
            let mut last_y = gp[1];
            let mut idx = 2usize;
            let mut err_x = 0f32;
            let mut err_y = 0f32;
            for _i in 1..str_len {
                let this_x = gp[idx];
                let this_y = gp[idx + 1];
                idx += 2;
                let xa = this_x - last_x + err_x;
                let ya = this_y - last_y + err_y;
                let xadv = round_to_int(xa);
                err_x = xa - xadv as f32;
                let yadv = round_to_int(ya);
                err_y = ya - yadv as f32;
                if yadv != 0 { use_y = true; }
                let slot = (_i - 1) as usize;
                x_adv[slot] = xadv;
                xy_adv[slot * 2] = xadv;
                xy_adv[slot * 2 + 1] = yadv;
                last_x = this_x;
                last_y = this_y;
            }
            // Last advance = 0 (JDK comment: raster drivers need sane value).
            if let Some(last) = x_adv.last_mut() { *last = 0; }
            let n2 = xy_adv.len();
            if n2 >= 2 { xy_adv[n2 - 2] = 0; xy_adv[n2 - 1] = 0; }
        }
    }
    let adv_ptr: *const i32 = if glyph_pos.is_some() && str_len > 0 {
        if use_y {
            flags |= J2D_ETO_PDY;
            xy_adv.as_ptr()
        } else {
            x_adv.as_ptr()
        }
    } else {
        std::ptr::null()
    };
    unsafe {
        ExtTextOutW(dc, pos_x, pos_y, flags, std::ptr::null(),
                    w_text.as_ptr(), str_len as u32, adv_ptr);
    }
    Ok(())
}

// ---- drawDIBImage / reverseDIB ----

/// reverseDIB — bottom-up, DWORD-aligned copy (0xFF pad).
fn reverse_dib(image: &[u8], src_w: i64, src_h: i64, bpp: i32) -> Option<Vec<u8>> {
    let img_w_bytes = match bpp {
        24 => src_w * 3,
        8 => src_w,
        1 => (src_w + 7) / 8,
        4 => (src_w + 1) / 2,
        _ => src_w * bpp as i64 / 8,
    };
    let pad = if img_w_bytes % 4 != 0 { 4 - img_w_bytes % 4 } else { 0 };
    let line = (img_w_bytes + pad) as usize;
    let h = src_h.max(0) as usize;
    let mut out = vec![0xFFu8; line * h];
    let src_line = img_w_bytes as usize;
    for i in (0..h).rev() {
        let dst = i * line;
        let src = i * src_line;
        if src + src_line <= image.len() {
            out[dst..dst + src_line].copy_from_slice(&image[src..src + src_line]);
        }
    }
    Some(out)
}

/// drawDIBImage(printDC, image, destX..srcHeight, bitCount, bmiColors)
fn draw_dib_image<'a>(loader: &ClassLoader<'a>, _j: &JobCtx<'a>,
                      a: &[Value<'a>], _o: &mut dyn io::Write) -> io::Result<()> {
    let dc = dc_arg(a);
    if dc.is_null() { return Ok(()); }
    let img = prim_vec(loader, a.get(1), arr_byte)
        .map(|v| v.into_iter().map(|b| b as u8).collect::<Vec<u8>>())
        .unwrap_or_default();
    let dest_x = round_to_long(arg_f32(a.get(2)));
    let dest_y = round_to_long(arg_f32(a.get(3)));
    let dest_w = round_to_long(arg_f32(a.get(4)));
    let dest_h = round_to_long(arg_f32(a.get(5)));
    let src_x = round_to_long(arg_f32(a.get(6)));
    let src_y = round_to_long(arg_f32(a.get(7)));
    let src_w = round_to_long(arg_f32(a.get(8)));
    let src_h = round_to_long(arg_f32(a.get(9)));
    let bit_count = arg_i32(a.get(10)) as u16;
    let colors = prim_vec(loader, a.get(11), arr_byte)
        .map(|v| v.into_iter().map(|b| b as u8).collect::<Vec<u8>>())
        .unwrap_or_default();

    let mut bmi = bitmap_info(src_w, src_h, bit_count, &[]);
    // palette: min(1<<bitCount,256) RGBQUADs
    let num_cols = ((1usize << bit_count.min(8)) as usize).min(256);
    let n = (num_cols * 4).min(colors.len());
    if n > 0 {
        bmi.truncate(40);
        bmi.extend_from_slice(&colors[..n]);
    }
    if let Some(dib) = reverse_dib(&img, src_w as i64, src_h as i64, bit_count as i32) {
        unsafe {
            StretchDIBits(dc, dest_x, dest_y, dest_w, dest_h,
                          src_x, src_y, src_w, src_h,
                          dib.as_ptr(), bmi.as_ptr(), DIB_RGB_COLORS, SRCCOPY);
        }
    }
    Ok(())
}

// ---- Job-level natives ----

/// setNativeCopies(copies)
fn set_native_copies<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>,
                         args: &[Value<'a>], output: &mut dyn io::Write) -> io::Result<()> {
    let h = pj_hdevmode(loader, job, output)?;
    if h.is_null() { return Ok(()); }
    let copies = arg_i32(args.get(0)).min(i16::MAX as i32) as i16;
    if let Some(mut dm) = devmode_read(h) {
        devmode_set_i16(&mut dm, OFF_DM_COPIES, copies);
        dm_or_fields(&mut dm, DM_COPIES);
        devmode_write(h, &dm);
    }
    Ok(())
}

/// AwtPrintControl::getDevmode — DocumentProperties DM_OUT_BUFFER DEVMODE.
fn get_devmode_global(printer_name: &[u16]) -> Option<*mut c_void> {
    unsafe {
        let mut hp: *mut c_void = std::ptr::null_mut();
        if OpenPrinterW(printer_name.as_ptr(), &mut hp, std::ptr::null()) == 0 || hp.is_null() {
            return None;
        }
        let needed = DocumentPropertiesW(std::ptr::null_mut(), hp, printer_name.as_ptr(),
                                         std::ptr::null_mut(), std::ptr::null(), 0);
        if needed <= 0 { ClosePrinter(hp); return None; }
        let h = GlobalAlloc(GHND, needed as usize);
        if h.is_null() { ClosePrinter(hp); return None; }
        let dst = GlobalLock(h) as *mut u8;
        if dst.is_null() { GlobalFree(h); ClosePrinter(hp); return None; }
        let r = DocumentPropertiesW(std::ptr::null_mut(), hp, printer_name.as_ptr(),
                                    dst, std::ptr::null(), DM_OUT_BUFFER);
        GlobalUnlock(h);
        ClosePrinter(hp);
        if r != IDOK { GlobalFree(h); return None; }
        Some(h)
    }
}

/// getDefaultPage(page)
fn get_default_page<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>,
                        args: &[Value<'a>], output: &mut dyn io::Write) -> io::Result<()> {
    init_printer(loader, job, output)?;
    let h_dev_names = pj_hdevnames(loader, job, output)?;
    let hdc = pj_hdc(loader, job, output)?;
    if h_dev_names.is_null() || hdc.is_null() { return Ok(()); }
    let Some(page) = arg_obj(args.get(0)) else { return Ok(()) };

    // printer name from DEVNAMES
    let printer_name = unsafe {
        let g = GlobalLock(h_dev_names);
        if g.is_null() { return Ok(()); }
        let size = GlobalSize(h_dev_names);
        let buf = std::slice::from_raw_parts(g as *const u8, size);
        let wdev = if buf.len() >= 2 { u16::from_le_bytes([buf[0], buf[1]]) as usize } else { 0 };
        let name = buf_wstr(buf, wdev * 2, g as usize).map(|s| wide(&s));
        GlobalUnlock(h_dev_names);
        name
    };
    let Some(pname) = printer_name else { return Ok(()) };

    // OpenPrinter + getDevmode (DocumentProperties DM_OUT_BUFFER)
    let Some(h_dev_mode_local) = get_devmode_global(&pname) else {
        return Ok(());
    };
    // pDevMode fields check
    let (has_paper, orient_landscape) = {
        let mut r = (false, false);
        if let Some(dm) = devmode_read(h_dev_mode_local) {
            let f = dm_u32(&dm, OFF_DM_FIELDS);
            r.0 = f & (DM_PAPERSIZE | DM_PAPERLENGTH | DM_PAPERWIDTH) != 0;
            r.1 = f & DM_ORIENTATION != 0
                && devmode_i16(&dm, OFF_DM_ORIENTATION) == DMORIENT_LANDSCAPE as i16;
        }
        unsafe { GlobalFree(h_dev_mode_local) };
        r
    };
    if !has_paper {
        set_bool_field(loader, job.handle, b"noDefaultPrinter", true);
        return Ok(());
    }

    // units from locale
    let units = if psd_measure_flag() == PSD_INHUNDREDTHSOFMILLIMETERS {
        MM_HIMETRIC
    } else {
        MM_HIENGLISH
    };
    unsafe {
        let width = GetDeviceCaps(hdc, PHYSICALWIDTH).max(0) as f64;
        let height = GetDeviceCaps(hdc, PHYSICALHEIGHT).max(0) as f64;
        let resx = GetDeviceCaps(hdc, LOGPIXELSX).max(1) as f64;
        let resy = GetDeviceCaps(hdc, LOGPIXELSY).max(1) as f64;
        let w = width / resx;
        let h = height / resy;
        let paper_size = [
            convert_from_points(w * 72.0, units) as i32,
            convert_from_points(h * 72.0, units) as i32,
        ];
        // margins = 1 inch
        let m = convert_from_points(72.0, units) as i32;
        let margins = [m, m, m, m];
        if let Some(paper) = page_get_paper(loader, page, output)? {
            paper_set_values(loader, paper, paper_size, margins, units, output)?;
            page_set_paper(loader, page, paper, output)?;
            let orient = if orient_landscape { PAGEFORMAT_LANDSCAPE } else { PAGEFORMAT_PORTRAIT };
            page_set_orientation(loader, page, orient, output)?;
        }
    }
    Ok(())
}

/// validatePaper(origPaper, newPaper)
fn validate_paper<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>,
                      args: &[Value<'a>], output: &mut dyn io::Write) -> io::Result<()> {
    let mut print_dc = pj_hdc(loader, job, output)?;
    let mut h_dev_mode = pj_hdevmode(loader, job, output)?;
    let mut h_dev_names = pj_hdevnames(loader, job, output)?;
    let mut private_dc = false;

    if print_dc.is_null() {
        let mut pd = PrintDlg::new();
        pd.flags = PD_RETURNDEFAULT | PD_RETURNDC;
        unsafe {
            if PrintDlgW(&mut pd) != 0 {
                print_dc = pd.h_dc;
                h_dev_mode = pd.h_dev_mode;
                h_dev_names = pd.h_dev_names;
                private_dc = true;
            }
        }
    }
    if print_dc.is_null() {
        return Err(printer_exception(loader, "Invalid printDC"));
    }

    let orig = arg_obj(args.get(0));
    let newp = arg_obj(args.get(1));
    let (Some(orig), Some(newp)) = (orig, newp) else {
        if private_dc {
            unsafe { if !print_dc.is_null() { DeleteDC(print_dc); } };
            if !h_dev_mode.is_null() { unsafe { GlobalFree(h_dev_mode); } };
            if !h_dev_names.is_null() { unsafe { GlobalFree(h_dev_names); } };
        }
        return Ok(());
    };

    let epsilon = 0.10f64;
    let mut dm_paper_size = read_i32_field(loader, job.handle, b"mPrintPaperSize")
        .map(|v| v as u16).unwrap_or(0);

    // orig paper values
    let pw = java_obj_double(loader, orig, b"getWidth", output)?;
    let ph = java_obj_double(loader, orig, b"getHeight", output)?;
    let mut ix = java_obj_double(loader, orig, b"getImageableX", output)?;
    let mut iy = java_obj_double(loader, orig, b"getImageableY", output)?;
    let mut iw = java_obj_double(loader, orig, b"getImageableWidth", output)?;
    let mut ih = java_obj_double(loader, orig, b"getImageableHeight", output)?;

    let (paper_w, paper_h, out_ps) = match_paper_size(
        print_dc, h_dev_mode, h_dev_names, pw, ph, dm_paper_size);
    dm_paper_size = out_ps;
    let _ = dm_paper_size;

    unsafe {
        let mut xres = GetDeviceCaps(print_dc, LOGPIXELSX).max(1) as f64;
        let mut yres = GetDeviceCaps(print_dc, LOGPIXELSY).max(1) as f64;
        let mut xorg = GetDeviceCaps(print_dc, PHYSICALOFFSETX).max(0) as f64;
        let mut yorg = GetDeviceCaps(print_dc, PHYSICALOFFSETY).max(0) as f64;
        let mut iwd = GetDeviceCaps(print_dc, HORZRES).max(0) as f64;
        let mut ihgt = GetDeviceCaps(print_dc, VERTRES).max(0) as f64;

        // Landscape devmode with portrait DC → swap axes.
        if devmode_orientation_from_hglobal(h_dev_mode) == DMORIENT_LANDSCAPE
            && iwd > ihgt
        {
            std::mem::swap(&mut xres, &mut yres);
            std::mem::swap(&mut xorg, &mut yorg);
            std::mem::swap(&mut iwd, &mut ihgt);
        }

        let img_x = xorg * 72.0 / xres;
        let img_y = yorg * 72.0 / yres;
        let img_wid = iwd * 72.0 / xres;
        let img_hgt = ihgt * 72.0 / yres;

        if ix < 0.0 { ix = 0.0; }
        if iy < 0.0 { iy = 0.0; }
        if iw < 0.0 { iw = 0.0; }
        if ih < 0.0 { ih = 0.0; }
        if ix + epsilon < img_x { ix = img_x; }
        if iy + epsilon < img_y { iy = img_y; }
        if iw + epsilon > img_wid { iw = img_wid; }
        if ih + epsilon > img_hgt { ih = img_hgt; }
        if ix + iw + epsilon > img_x + img_wid { ix = img_x + img_wid - iw; }
        if iy + ih + epsilon > img_y + img_hgt { iy = img_y + img_hgt - ih; }

        java_obj_void(loader, newp, b"setSize", b"(DD)V",
                      &[Value::Double(paper_w), Value::Double(paper_h)], output)?;
        java_obj_void(loader, newp, b"setImageableArea", b"(DDDD)V",
                      &[Value::Double(ix), Value::Double(iy),
                        Value::Double(iw), Value::Double(ih)], output)?;
    }

    if private_dc {
        unsafe {
            if !print_dc.is_null() { DeleteDC(print_dc); };
            if !h_dev_mode.is_null() { GlobalFree(h_dev_mode); };
            if !h_dev_names.is_null() { GlobalFree(h_dev_names); };
        }
    }
    Ok(())
}

/// setNativePrintService(printerName)
fn set_native_print_service<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>,
                                args: &[Value<'a>], output: &mut dyn io::Write) -> io::Result<()> {
    let Some(name) = java_string(loader, args.get(0)) else { return Ok(()) };
    let pname = wide(&name);
    let old_dc = pj_hdc(loader, job, output)?;
    if !old_dc.is_null() {
        delete_print_dc(old_dc);
    }
    let dc = unsafe { CreateDCW(wide_static("WINSPOOL").as_ptr(), pname.as_ptr(),
                               std::ptr::null(), std::ptr::null()) };
    if dc.is_null() {
        return Err(printer_exception(loader, "Invalid name of PrintService."));
    }
    pj_set_hdc(loader, job, dc, output)?;

    // Free old devmode/devnames.
    let old_dm = pj_hdevmode(loader, job, output)?;
    if !old_dm.is_null() { unsafe { GlobalFree(old_dm) }; pj_set_hdevmode(loader, job, std::ptr::null_mut(), output)?; }
    let old_dn = pj_hdevnames(loader, job, output)?;
    if !old_dn.is_null() { unsafe { GlobalFree(old_dn) }; pj_set_hdevnames(loader, job, std::ptr::null_mut(), output)?; }

    if let Some((h_dm, h_dn)) = set_printer_device(&pname) {
        pj_set_hdevmode(loader, job, h_dm, output)?;
        pj_set_hdevnames(loader, job, h_dn, output)?;
        // driver flags from devmode dmFields
        if let Some(dm) = devmode_read(h_dm) {
            let f = dm_u32(&dm, OFF_DM_FIELDS);
            set_bool_field(loader, job.handle, b"driverDoesMultipleCopies", f & DM_COPIES != 0);
            set_bool_field(loader, job.handle, b"driverDoesCollation", f & DM_COLLATE != 0);
        }
    }
    set_capabilities(loader, job, dc as isize, output)?;
    Ok(())
}

/// getNativePrintService → String (DEVNAMES device name)
fn get_native_print_service<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>,
                                output: &mut dyn io::Write) -> io::Result<Value<'a>> {
    let h = pj_hdevnames(loader, job, output)?;
    if h.is_null() { return Ok(Value::Null); }
    unsafe {
        let g = GlobalLock(h);
        if g.is_null() { return Ok(Value::Null); }
        let size = GlobalSize(h);
        let buf = std::slice::from_raw_parts(g as *const u8, size);
        if buf.len() < 6 {
            GlobalUnlock(h);
            return Ok(Value::Null);
        }
        let wdev = u16::from_le_bytes([buf[0], buf[1]]) as usize;
        let name = buf_wstr(buf, wdev * 2, g as usize).unwrap_or_default();
        GlobalUnlock(h);
        Ok(Value::HostString(loader.storage.alloc_str(&name)))
    }
}

/// updateJobAttributes — DEVMODE → setJobAttributes Java callback.
fn update_job_attributes<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>,
                              attr_set: usize, devmode: &[u8],
                              output: &mut dyn io::Write) -> io::Result<()> {
    let mut dm_values = 0u32;
    let mut x_res = 0i32;
    let mut y_res = 0i32;
    let fields = dm_u32(devmode, OFF_DM_FIELDS);

    if fields & DM_COLOR != 0 && devmode_u16(devmode, OFF_DM_COLOR) == DMCOLOR_COLOR {
        dm_values |= SET_COLOR;
    }
    if fields & DM_ORIENTATION != 0
        && devmode_u16(devmode, OFF_DM_ORIENTATION) == DMORIENT_LANDSCAPE
    {
        dm_values |= SET_ORIENTATION;
    }
    if fields & DM_COLLATE != 0 && devmode_u16(devmode, OFF_DM_COLLATE) == DMCOLLATE_TRUE {
        dm_values |= SET_COLLATED;
    }
    if fields & DM_PRINTQUALITY != 0 {
        let pq = devmode_i16(devmode, OFF_DM_PRINT_QUALITY);
        if pq < 0 {
            if pq == DMRES_HIGH {
                dm_values |= SET_RES_HIGH;
            } else if pq == DMRES_LOW || pq == DMRES_DRAFT {
                dm_values |= SET_RES_LOW;
            }
        } else {
            x_res = pq as i32;
            y_res = if fields & DM_YRESOLUTION != 0 {
                devmode_u16(devmode, OFF_DM_Y_RESOLUTION) as i32
            } else {
                pq as i32
            };
        }
    }
    if fields & DM_DUPLEX != 0 {
        let dup = devmode_u16(devmode, OFF_DM_DUPLEX);
        if dup == DMDUP_HORIZONTAL {
            dm_values |= SET_DUP_HORIZONTAL;
        } else if dup == DMDUP_VERTICAL {
            dm_values |= SET_DUP_VERTICAL;
        }
    }

    // wJob.setJobAttributes(attrSet, fields, dmValues, copies, paperSize,
    //                       paperW, paperL, source, xRes, yRes)
    let mut call = JavaCallArguments::with_receiver(job.control);
    call.push_oop(Value::Object(attr_set));
    for v in [
        fields as i32,
        dm_values as i32,
        devmode_i16(devmode, OFF_DM_COPIES) as i32,
        devmode_u16(devmode, OFF_DM_PAPER_SIZE) as i32,
        devmode_i16(devmode, OFF_DM_PAPER_WIDTH) as i32,
        devmode_i16(devmode, OFF_DM_PAPER_LENGTH) as i32,
        devmode_i16(devmode, OFF_DM_DEFAULT_SOURCE) as i32,
        x_res,
        y_res,
    ] {
        call.push_int(v);
    }
    JavaCalls::call_special(
        loader, &job.klass, b"setJobAttributes",
        b"(Ljavax/print/attribute/PrintRequestAttributeSet;IIIIIIIII)V",
        &call, output,
    )?;
    Ok(())
}

/// showDocProperties(hWnd, aset, dmFields, copies, collate, color, duplex,
///                   orient, paper, bin, xres_quality, yres) → bool
fn show_doc_properties<'a>(loader: &ClassLoader<'a>, job: &JobCtx<'a>,
                           args: &[Value<'a>], output: &mut dyn io::Write) -> io::Result<bool> {
    let h_dev_mode = pj_hdevmode(loader, job, output)?;
    let h_dev_names = pj_hdevnames(loader, job, output)?;
    if h_dev_mode.is_null() || h_dev_names.is_null() {
        return Ok(false);
    }
    let mut ok = false;
    unsafe {
        let gm = GlobalLock(h_dev_mode);
        if gm.is_null() { return Ok(false); }
        let dm_ptr = gm as *mut u8;
        let gn = GlobalLock(h_dev_names);
        if gn.is_null() { GlobalUnlock(h_dev_mode); return Ok(false); }
        let nbuf = std::slice::from_raw_parts(gn as *const u8, GlobalSize(h_dev_names));
        if nbuf.len() < 4 {
            GlobalUnlock(h_dev_names); GlobalUnlock(h_dev_mode);
            return Ok(false);
        }
        let wdev = u16::from_le_bytes([nbuf[0], nbuf[1]]) as usize;
        let printer_name = buf_wstr(nbuf, wdev * 2, gn as usize)
            .map(|s| wide(&s)).unwrap_or_default();

        let mut hp: *mut c_void = std::ptr::null_mut();
        if !printer_name.is_empty()
            && OpenPrinterW(printer_name.as_ptr(), &mut hp, std::ptr::null()) != 0
            && !hp.is_null()
        {
            // Apply attribute values into DEVMODE (JDK order).
            let dm_fields = arg_i32(args.get(2)) as u32;
            dm_or_fields_at(dm_ptr, dm_fields);
            let copies = arg_i32(args.get(3)) as i16;
            let collate = arg_i32(args.get(4)) as u16;
            let color = arg_i32(args.get(5)) as u16;
            let duplex = arg_i32(args.get(6)) as u16;
            let orient = arg_i32(args.get(7)) as u16;
            let paper = arg_i32(args.get(8)) as u16;
            let bin = arg_i32(args.get(9)) as i16;
            let xres_q = arg_i32(args.get(10)) as u16;
            let yres = arg_i32(args.get(11)) as u16;
            write_dm(dm_ptr, OFF_DM_COPIES, &copies.to_le_bytes());
            write_dm(dm_ptr, OFF_DM_COLLATE, &collate.to_le_bytes());
            write_dm(dm_ptr, OFF_DM_COLOR, &color.to_le_bytes());
            write_dm(dm_ptr, OFF_DM_DUPLEX, &duplex.to_le_bytes());
            write_dm(dm_ptr, OFF_DM_ORIENTATION, &orient.to_le_bytes());
            write_dm(dm_ptr, OFF_DM_PRINT_QUALITY, &xres_q.to_le_bytes());
            write_dm(dm_ptr, OFF_DM_Y_RESOLUTION, &yres.to_le_bytes());
            write_dm(dm_ptr, OFF_DM_PAPER_SIZE, &paper.to_le_bytes());
            write_dm(dm_ptr, OFF_DM_DEFAULT_SOURCE, &bin.to_le_bytes());

            let hwnd_parent = arg_i64(args.get(0)) as *mut c_void;
            let r = DocumentPropertiesW(hwnd_parent, hp, printer_name.as_ptr(),
                                        dm_ptr, dm_ptr,
                                        DM_IN_BUFFER | DM_OUT_BUFFER | DM_IN_PROMPT);
            if r == IDOK {
                let dm_copy = std::slice::from_raw_parts(dm_ptr, devmode_size(h_dev_mode))
                    .to_vec();
                let attr_set = arg_obj(args.get(1)).unwrap_or(0);
                update_job_attributes(loader, job, attr_set, &dm_copy, output)?;
                ok = true;
            }
            ClosePrinter(hp);
        }
        GlobalUnlock(h_dev_names);
        GlobalUnlock(h_dev_mode);
    }
    Ok(ok)
}

unsafe fn write_dm(ptr: *mut u8, off: usize, bytes: &[u8]) {
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr.add(off), bytes.len());
}
unsafe fn dm_or_fields_at(ptr: *mut u8, bits: u32) {
    let cur = u32::from_le_bytes([
        *ptr.add(OFF_DM_FIELDS), *ptr.add(OFF_DM_FIELDS + 1),
        *ptr.add(OFF_DM_FIELDS + 2), *ptr.add(OFF_DM_FIELDS + 3)]);
    write_dm(ptr, OFF_DM_FIELDS, &(cur | bits).to_le_bytes());
}


/// moveTo/lineTo/polyBezierTo — (JFF)V / (JFFFFFF)V, printDC passed directly.
fn path_coord(args: &[Value]) -> (*mut c_void, i32, i32) {
    let dc = arg_i64(args.get(0)) as *mut c_void;
    (dc, round_to_long(arg_f32(args.get(1))), round_to_long(arg_f32(args.get(2))))
}

// ---------------------------------------------------------------------------
// Dispatcher for all WPrinterJob natives
// ---------------------------------------------------------------------------

/// `self` is the WPrinterJob object handle (arguments[0] for instance natives).
/// Returns Some(Value) for natives with a return value, None for void.
pub(crate) fn printer_job<'a>(
    loader: &ClassLoader<'a>,
    this: usize,
    name: &[u8],
    args: &[Value<'a>],
    output: &mut dyn io::Write,
) -> io::Result<Option<Value<'a>>> {
    let Some(klass) = obj_klass(loader, this) else { return Ok(None) };
    bytecodeInterpreter::initialize(loader, &klass, output, 0)?;
    let job = JobCtx { control: Value::Object(this), klass, handle: this };
    let a = &args[1.min(args.len())..]; // skip `this` for instance natives

    match name {
        b"initPrinter" => { init_printer(loader, &job, output)?; Ok(Some(Value::Null)) }
        b"setNativeCopies" => { set_native_copies(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"getDefaultPage" => { get_default_page(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"validatePaper" => { validate_paper(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"_startDoc" => Ok(Some(Value::Int(start_doc(loader, &job, a, output)? as i32))),
        b"endDoc" => { end_doc(loader, &job, output)?; Ok(Some(Value::Null)) }
        b"abortDoc" => { abort_doc(loader, &job, output)?; Ok(Some(Value::Null)) }
        b"deleteDC" => { delete_dc(args, &args[1.min(args.len())..]); Ok(Some(Value::Null)) }
        b"moveTo" => {
            let (dc, x, y) = path_coord(a);
            if !dc.is_null() { unsafe { MoveToEx(dc, x, y, std::ptr::null_mut()); } }
            Ok(Some(Value::Null))
        }
        b"lineTo" => {
            let (dc, x, y) = path_coord(a);
            if !dc.is_null() { unsafe { LineTo(dc, x, y); } }
            Ok(Some(Value::Null))
        }
        b"polyBezierTo" => {
            let dc = arg_i64(a.get(0)) as *mut c_void;
            if !dc.is_null() {
                let pts = [
                    PointI { x: round_to_long(arg_f32(a.get(1))), y: round_to_long(arg_f32(a.get(2))) },
                    PointI { x: round_to_long(arg_f32(a.get(3))), y: round_to_long(arg_f32(a.get(4))) },
                    PointI { x: round_to_long(arg_f32(a.get(5))), y: round_to_long(arg_f32(a.get(6))) },
                ];
                unsafe { PolyBezierTo(dc, pts.as_ptr(), 3); }
            }
            Ok(Some(Value::Null))
        }
        b"deviceStartPage" => { device_start_page(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"deviceEndPage" => { device_end_page(loader, &job, output)?; Ok(Some(Value::Null)) }
        b"printBand" => { print_band(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"beginPath" => { begin_path(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"endPath" => { end_path(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"closeFigure" => { close_figure(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"fillPath" => { fill_path(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"selectClipPath" => { select_clip_path(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"setPolyFillMode" => { set_poly_fill_mode(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"setGraphicsMode" => { set_graphics_mode(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"setAdvancedGraphicsMode" => {
            Ok(Some(Value::Int(set_advanced_graphics_mode(loader, &job, a, output)?)))
        }
        b"scale" => { scale_dc(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"getWorldTransform" => { get_world_transform(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"setWorldTransform" => { set_world_transform(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"selectSolidBrush" => { select_solid_brush(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"getPenX" => Ok(Some(Value::Int(get_pen_x(loader, &job, a, output)?))),
        b"getPenY" => Ok(Some(Value::Int(get_pen_y(loader, &job, a, output)?))),
        b"frameRect" => { frame_rect(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"fillRect" => { fill_rect(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"selectPen" => { select_pen(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"selectStylePen" => {
            Ok(Some(Value::Int(select_style_pen(loader, &job, a, output)? as i32)))
        }
        b"setFont" => Ok(Some(Value::Int(set_font(loader, &job, a, output)? as i32))),
        b"setTextColor" => { set_text_color(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"getGDIAdvance" => {
            Ok(Some(Value::Int(get_gdi_advance(loader, &job, a, output)?)))
        }
        b"textOut" => { text_out(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"drawDIBImage" => { draw_dib_image(loader, &job, a, output)?; Ok(Some(Value::Null)) }
        b"setNativePrintService" => {
            set_native_print_service(loader, &job, a, output)?;
            Ok(Some(Value::Null))
        }
        b"getNativePrintService" => get_native_print_service(loader, &job, output).map(Some),
        b"showDocProperties" => {
            Ok(Some(Value::Int(show_doc_properties(loader, &job, a, output)? as i32)))
        }
        _ => Ok(None),
    }
}

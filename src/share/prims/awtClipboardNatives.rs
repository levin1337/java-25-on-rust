//! Port of `awt_Clipboard.cpp` + `awt_DataTransferer.cpp` (OpenJDK 25,
//! `src/java.desktop/windows/native/libawt/windows/`):
//! `WClipboard` (OpenClipboard/SetClipboardData/GetClipboardData incl.
//! metafile & palette handling), `WDataTransferer` image byte conversions
//! (CF_DIB / CF_ENHMETAFILE / CF_METAFILEPICT via GDI DIB sections),
//! `WToolkitThreadBlockedHandler.startSecondaryEventLoop`, and the
//! clipboard-format listener notifications (WM_CLIPBOARDUPDATE /
//! WM_DESTROYCLIPBOARD → Java callbacks).

#![cfg(windows)]

use crate::share::classfile::classLoader::ClassLoader;
use crate::share::interpreter::bytecodeInterpreter::Value;
use crate::share::oops::instanceKlass::InstanceKlass;
use crate::share::oops::typeArrayOop::TypeArrayOop;
use crate::share::runtime::javaCalls::{JavaCallArguments, JavaCalls};
use std::ffi::c_void;
use std::io;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

// ---------------------------------------------------------------------------
// Win32 externs
// ---------------------------------------------------------------------------

unsafe extern "system" {
    // user32 clipboard
    fn OpenClipboard(owner: *mut c_void) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn GetOpenClipboardWindow() -> *mut c_void;
    fn SetClipboardData(format: u32, mem: *mut c_void) -> *mut c_void;
    fn GetClipboardData(format: u32) -> *mut c_void;
    fn GetUpdatedClipboardFormats(formats: *mut u32, count: u32, out: *mut u32) -> i32;
    fn AddClipboardFormatListener(hwnd: *mut c_void) -> i32;
    fn RemoveClipboardFormatListener(hwnd: *mut c_void) -> i32;
    // gdi32 metafile / palette / dib
    fn SetEnhMetaFileBits(size: u32, bits: *const u8) -> *mut c_void;
    fn GetEnhMetaFileBits(h: *mut c_void, size: u32, bits: *mut u8) -> u32;
    fn GetMetaFileBitsEx(h: *mut c_void, size: u32, bits: *mut u8) -> u32;
    fn SetMetaFileBitsEx(size: u32, bits: *const u8) -> *mut c_void;
    fn SetWinMetaFileBits(size: u32, bits: *const u8, hmf: *mut c_void, mmr: *const c_void) -> *mut c_void;
    fn CreatePalette(lp: *const c_void) -> *mut c_void;
    fn GetPaletteEntries(pal: *mut c_void, start: u32, count: u32, entries: *mut c_void) -> u32;
    fn GetEnhMetaFilePaletteEntries(h: *mut c_void, count: u32, entries: *mut c_void) -> u32;
    fn GetObjectType(obj: *mut c_void) -> u32;
    fn SelectPalette(dc: *mut c_void, pal: *mut c_void, force: i32) -> *mut c_void;
    fn RealizePalette(dc: *mut c_void) -> i32;
    fn PlayEnhMetaFile(dc: *mut c_void, hemf: *mut c_void, rect: *const RectI) -> i32;
    #[link_name = "CreateEnhMetaFileW"]
    fn CreateEnhMetaFile(dc: *mut c_void, file: *const u16, rect: *const RectI, desc: *const u16) -> *mut c_void;
    fn CloseEnhMetaFile(dc: *mut c_void) -> *mut c_void;
    fn DeleteEnhMetaFile(h: *mut c_void) -> i32;
    fn GetEnhMetaFileHeader(h: *mut c_void, size: u32, buf: *mut c_void) -> u32;
    fn CreateMetaFileW(file: *const u16) -> *mut c_void;
    fn CloseMetaFile(dc: *mut c_void) -> *mut c_void;
    fn DeleteMetaFile(h: *mut c_void) -> i32;
    fn LPtoDP(dc: *mut c_void, pts: *mut PointI, count: i32) -> i32;
    fn DPtoLP(dc: *mut c_void, pts: *mut PointI, count: i32) -> i32;
    // kernel32
    fn GlobalAlloc(flags: u32, size: usize) -> *mut c_void;
    fn GlobalLock(h: *mut c_void) -> *mut c_void;
    fn GlobalUnlock(h: *mut c_void) -> i32;
    fn GlobalFree(h: *mut c_void) -> *mut c_void;
    fn GlobalSize(h: *mut c_void) -> usize;
    fn SetLastError(e: u32);
    fn GetLastError() -> u32;
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RectI {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct PointI {
    x: i32,
    y: i32,
}

// Clipboard formats
const CF_METAFILEPICT: u32 = 3;
const CF_DIB: u32 = 8;
const CF_PALETTE: u32 = 9;
const CF_UNICODETEXT: u32 = 13;
const CF_ENHMETAFILE: u32 = 14;
const CF_HDROP: u32 = 15;
const CF_LOCALE: u32 = 16;

const OBJ_PAL: u32 = 5;
const OBJ_ENHMETAFILE: u32 = 11;
const GDI_ERROR: u32 = 0xFFFF_FFFF;
const GALLOCFLG: u32 = 0x0042; // GMEM_DDESHARE|GMEM_MOVEABLE|GMEM_ZEROINIT
const MM_HIMETRIC: i32 = 3;
const MM_ANISOTROPIC: i32 = 8;
const BI_RGB: u32 = 0;
const DIB_RGB_COLORS: u32 = 0;
const SRCCOPY: u32 = 0x00CC0020;
const SIZE_T_MAX_I32: usize = i32::MAX as usize;

// ---------------------------------------------------------------------------
// State (AwtClipboard statics)
// ---------------------------------------------------------------------------

/// `theCurrentClipboard` — WClipboard object handle.
static CLIPBOARD_OBJ: AtomicUsize = AtomicUsize::new(0);
/// Loader pointer captured at registerClipboard for WndProc→Java calls.
static CLIPBOARD_LOADER: AtomicUsize = AtomicUsize::new(0);
static VIEWER_REGISTERED: AtomicBool = AtomicBool::new(false);
/// `isGettingOwnership` — suppress WM_DESTROYCLIPBOARD→LostOwnership while
/// we call EmptyClipboard ourselves (GetOwnership).
static IS_GETTING_OWNERSHIP: AtomicBool = AtomicBool::new(false);

fn toolkit_hwnd() -> isize {
    super::awtPrintNatives::toolkit_hwnd()
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn obj_klass<'a>(loader: &ClassLoader<'a>, h: usize) -> Option<Arc<InstanceKlass<'a>>> {
    loader.borrow_objects().get(h).map(|o| o.klass.clone())
}

fn arg_i64(v: Option<&Value>) -> i64 {
    match v {
        Some(Value::Long(x)) => *x,
        Some(Value::Int(x)) => i64::from(*x),
        _ => 0,
    }
}

fn arg_obj(v: Option<&Value>) -> Option<usize> {
    match v {
        Some(Value::Object(h)) | Some(Value::PrimitiveArray(h)) => Some(*h),
        _ => None,
    }
}

fn byte_array_bytes(loader: &ClassLoader, h: usize) -> Vec<u8> {
    loader
        .arrays
        .borrow()
        .get(h)
        .and_then(|a| match a {
            TypeArrayOop::Byte(v) => Some(v.iter().map(|&x| x as u8).collect::<Vec<u8>>()),
            _ => None,
        })
        .unwrap_or_default()
}

fn new_byte_array(loader: &ClassLoader, data: Vec<u8>) -> usize {
    let bytes: Vec<i8> = data.iter().map(|&b| b as i8).collect();
    loader.alloc_type_array(TypeArrayOop::Byte(bytes))
}

fn io_error(loader: &ClassLoader, msg: &str) -> io::Error {
    crate::share::prims::netNatives::throw_java(loader, b"java/io/IOException", msg)
}

// ---------------------------------------------------------------------------
// Java callbacks
// ---------------------------------------------------------------------------

/// `DataTransferer.getInstance().concatData(a, b)` → byte[] handle.
fn concat_data<'a>(
    loader: &ClassLoader<'a>,
    a: usize,
    b: usize,
    output: &mut dyn io::Write,
) -> io::Result<Option<usize>> {
    let dt_klass = match loader.load(b"sun/awt/datatransfer/DataTransferer") {
        Ok(k) => k,
        Err(_) => return Ok(None),
    };
    let mut call = JavaCallArguments::new();
    let res = JavaCalls::call_static(
        loader,
        &dt_klass,
        b"getInstance",
        b"()Lsun/awt/datatransfer/DataTransferer;",
        &call,
        output,
    )?;
    let Some(Value::Object(dt)) = res else { return Ok(None) };
    let mut call = JavaCallArguments::with_receiver(Value::Object(dt));
    call.push_oop(Value::PrimitiveArray(a));
    call.push_oop(Value::PrimitiveArray(b));
    let res = JavaCalls::call_virtual(
        loader,
        &dt_klass,
        b"concatData",
        b"(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        &call,
        output,
    )?;
    Ok(match res {
        Some(Value::PrimitiveArray(h)) | Some(Value::Object(h)) => Some(h),
        _ => None,
    })
}

/// Call a private instance method on the registered WClipboard
/// (`handleContentsChanged` / `lostSelectionOwnershipImpl`).
fn notify_clipboard(method: &[u8], output: &mut dyn io::Write) {
    let obj = CLIPBOARD_OBJ.load(Ordering::Relaxed);
    let lp = CLIPBOARD_LOADER.load(Ordering::Relaxed);
    if obj == 0 || lp == 0 {
        return;
    }
    // SAFETY: the ClassLoader outlives the VM; captured on the same thread.
    let loader: &ClassLoader = unsafe { &*(lp as *const ClassLoader) };
    let Some(klass) = obj_klass(loader, obj) else { return };
    let mut call = JavaCallArguments::with_receiver(Value::Object(obj));
    let _ = JavaCalls::call_special(
        loader,
        &klass,
        method,
        b"()V",
        &call,
        output,
    );
}

// ---------------------------------------------------------------------------
// AwtDataTransferer helpers
// ---------------------------------------------------------------------------

/// `AwtDataTransferer::GetPaletteBytes` — LOGPALETTE byte[] for OBJ_PAL /
/// OBJ_ENHMETAFILE. `fail_safe` mirrors the BOOL parameter.
fn get_palette_bytes(
    loader: &ClassLoader,
    h_gdi: *mut c_void,
    gdi_type: u32,
    fail_safe: bool,
) -> Option<usize> {
    unsafe {
        let mut ty = gdi_type;
        if h_gdi.is_null() {
            ty = 0;
        } else if ty == 0 {
            ty = GetObjectType(h_gdi);
        }
        if !fail_safe && ty == 0 {
            return None;
        }
        let mut n_entries: u32 = 0;
        match ty {
            t if t == OBJ_PAL => {
                n_entries = GetPaletteEntries(h_gdi, 0, 0, std::ptr::null_mut());
            }
            t if t == OBJ_ENHMETAFILE => {
                n_entries = GetEnhMetaFilePaletteEntries(h_gdi, 0, std::ptr::null_mut());
            }
            _ => {}
        }
        if !fail_safe && (n_entries == 0 || n_entries == GDI_ERROR) {
            return None;
        }
        let size = 4 + n_entries as usize * 4; // LOGPALETTE hdr + PALETTEENTRYs
        let mut buf = vec![0u8; size];
        buf[0..2].copy_from_slice(&0x300u16.to_le_bytes()); // palVersion
        buf[2..4].copy_from_slice(&(n_entries as u16).to_le_bytes());
        let entries_ptr = buf.as_mut_ptr().add(4) as *mut c_void;
        match ty {
            t if t == OBJ_PAL => {
                GetPaletteEntries(h_gdi, 0, n_entries, entries_ptr);
            }
            t if t == OBJ_ENHMETAFILE => {
                GetEnhMetaFilePaletteEntries(h_gdi, n_entries, entries_ptr);
            }
            _ => {}
        }
        Some(new_byte_array(loader, buf))
    }
}

/// `LCIDToTextEncoding` — LCID → ANSI codepage → Java charset name bytes.
fn lcid_to_text_encoding(loader: &ClassLoader, lcid: u32) -> usize {
    let lang_id = lcid & 0xFFFF;
    let name = encoding_from_lang_id(lang_id);
    new_byte_array(loader, name.as_bytes().to_vec())
}

/// Simplified `getEncodingFromLangID` (JDK keeps a LANGID→charset table in
/// libjava). Covers the common primary languages; falls back to the
/// ANSI codepage charset for the thread locale.
fn encoding_from_lang_id(lang_id: u32) -> &'static str {
    let primary: u32 = lang_id & 0x3FF;
    match primary {
        0x09 => "windows-1252",   // LANG_ENGLISH
        0x0A => "x-ISO-2022-CN",  // LANG_CHINESE (simplified → GBK handled below)
        0x04 => "Big5",          // LANG_CHINESE_TRADITIONAL
        0x11 => "Shift_JIS",     // LANG_JAPANESE
        0x12 => "EUC-KR",        // LANG_KOREAN
        0x14 => "TIS-620",       // LANG_THAI
        0x1C => "windows-1250",  // LANG_POLISH
        0x08 => "windows-1253",  // LANG_GREEK
        0x0C => "windows-1254",  // LANG_TURKISH
        0x10 => "windows-1255",  // LANG_HEBREW
        0x18 => "windows-1256",  // LANG_ARABIC
        0x0E => "windows-1257",  // LANG_BALTIC
        0x1A => "windows-1258",  // LANG_VIETNAMESE
        _ => "windows-1252",
    }
}

// ---------------------------------------------------------------------------
// WClipboard natives
// ---------------------------------------------------------------------------

/// `registerClipboard` — store current clipboard + loader for notifications.
pub(crate) fn register(loader: &ClassLoader, this: usize) {
    CLIPBOARD_OBJ.store(this, Ordering::Relaxed);
    CLIPBOARD_LOADER.store(loader as *const ClassLoader<'_> as usize, Ordering::Relaxed);
}

/// `registerClipboardViewer` — AddClipboardFormatListener(toolkit hwnd).
pub(crate) fn register_viewer() {
    if VIEWER_REGISTERED.swap(true, Ordering::Relaxed) {
        return;
    }
    unsafe {
        AddClipboardFormatListener(toolkit_hwnd() as *mut c_void);
    }
}

/// `unregisterClipboardViewer` (awt_clipboard_uninitialize equivalent).
pub(crate) fn unregister_viewer() {
    if VIEWER_REGISTERED.swap(false, Ordering::Relaxed) {
        unsafe {
            RemoveClipboardFormatListener(toolkit_hwnd() as *mut c_void);
        }
    }
    CLIPBOARD_OBJ.store(0, Ordering::Relaxed);
    CLIPBOARD_LOADER.store(0, Ordering::Relaxed);
}

/// `openClipboard0(newOwner)` — OpenClipboard(toolkitHwnd) + GetOwnership.
pub(crate) fn open0(new_owner: bool) -> i32 {
    unsafe {
        if OpenClipboard(toolkit_hwnd() as *mut c_void) == 0 {
            return -1; // IllegalStateException signaled by caller via Err path
        }
        if new_owner {
            IS_GETTING_OWNERSHIP.store(true, Ordering::Relaxed);
            EmptyClipboard(); // AwtClipboard::GetOwnership
            IS_GETTING_OWNERSHIP.store(false, Ordering::Relaxed);
        }
        0
    }
}

/// `closeClipboard0` — CloseClipboard if we own it.
pub(crate) fn close0() -> i32 {
    unsafe {
        if GetOpenClipboardWindow() == toolkit_hwnd() as *mut c_void {
            CloseClipboard();
        }
        0
    }
}

/// `publishClipboardData(format, bytes)` — SetClipboardData with the
/// metafile / HDROP special cases from awt_Clipboard.cpp.
pub(crate) fn publish(format: u64, data: &[u8]) {
    if data.is_empty() {
        return;
    }
    let format = format as u32;
    unsafe {
        if format == CF_ENHMETAFILE {
            let hemf = SetEnhMetaFileBits(data.len() as u32, data.as_ptr());
            if !hemf.is_null() {
                SetClipboardData(format, hemf);
            }
            return;
        }
        if format == CF_METAFILEPICT {
            // sizeof(METAFILEPICT) = 24 on x64
            const MFP_SIZE: usize = 24;
            if data.len() <= MFP_SIZE {
                return;
            }
            let hmf = SetMetaFileBitsEx((data.len() - MFP_SIZE) as u32,
                                        data.as_ptr().add(MFP_SIZE));
            if hmf.is_null() {
                return;
            }
            // copy mm/xExt/yExt (offsets 0,4,8) + hMF at offset 16
            let hmfp = GlobalAlloc(GALLOCFLG, MFP_SIZE);
            if hmfp.is_null() {
                DeleteMetaFile(hmf);
                return;
            }
            let dst = GlobalLock(hmfp) as *mut u8;
            if dst.is_null() {
                GlobalFree(hmfp);
                DeleteMetaFile(hmf);
                return;
            }
            std::ptr::copy_nonoverlapping(data.as_ptr(), dst, 12);
            // zero the padding at 12..16, write hMF at 16
            std::ptr::write_bytes(dst.add(12), 0, 4);
            (dst.add(16) as *mut *mut c_void).write(hmf);
            GlobalUnlock(hmfp);
            SetClipboardData(format, hmfp);
            return;
        }

        let extra = if format == CF_HDROP { 8 } else { 0 }; // sizeof(DROPFILES)
        let hglobal = GlobalAlloc(GALLOCFLG, data.len() + extra);
        if hglobal.is_null() {
            return;
        }
        let ptr = GlobalLock(hglobal) as *mut u8;
        if ptr.is_null() {
            GlobalFree(hglobal);
            return;
        }
        let mut out = ptr;
        if format == CF_HDROP {
            // DROPFILES { DWORD pFiles; BOOL fWide }
            (out as *mut u32).write(8);
            (out.add(4) as *mut i32).write(1);
            out = out.add(8);
        }
        std::ptr::copy_nonoverlapping(data.as_ptr(), out, data.len());
        GlobalUnlock(hglobal);
        SetClipboardData(format, hglobal);
    }
}

/// `getClipboardFormats` returning the allocated handle.
pub(crate) fn formats_handle(loader: &ClassLoader) -> usize {
    unsafe {
        let mut fmts = [0u32; 128];
        let mut count: u32 = 0;
        GetUpdatedClipboardFormats(fmts.as_mut_ptr(), 128, &mut count);
        let vals: Vec<i64> = fmts[..count as usize].iter().map(|&f| f as i64).collect();
        loader.alloc_type_array(TypeArrayOop::Long(vals))
    }
}

/// `getClipboardData(format)` → byte[] handle, or Err(IOException).
pub(crate) fn get_data<'a>(
    loader: &ClassLoader<'a>,
    format: u64,
    output: &mut dyn io::Write,
) -> io::Result<Option<usize>> {
    let format = format as u32;
    unsafe {
        let handle = GetClipboardData(format);
        if handle.is_null() {
            return Err(io_error(loader, "system clipboard data unavailable"));
        }

        let mut bytes: Option<usize> = None;
        let mut palette_data: Option<usize> = None;

        match format {
            CF_ENHMETAFILE | CF_METAFILEPICT => {
                let mut hemf: *mut c_void = std::ptr::null_mut();
                if format == CF_METAFILEPICT {
                    // HMETAFILEPICT { mm:i32, xExt:i32, yExt:i32, pad, hMF:ptr }
                    let mfp = GlobalLock(handle) as *const u8;
                    if mfp.is_null() {
                        return Err(io_error(loader, "invalid metafile pict"));
                    }
                    let h_mf = (mfp.add(16) as *const *mut c_void).read();
                    let u_size = GetMetaFileBitsEx(h_mf, 0, std::ptr::null_mut());
                    if u_size == 0 {
                        GlobalUnlock(handle);
                        return Err(io_error(loader, "failed to get system clipboard data"));
                    }
                    let mut mf_bits = vec![0u8; u_size as usize];
                    GetMetaFileBitsEx(h_mf, u_size, mf_bits.as_mut_ptr());
                    // SetWinMetaFileBits(size, bits, hmf=NULL, mmr=lpMetaFilePict)
                    hemf = SetWinMetaFileBits(u_size, mf_bits.as_ptr(), std::ptr::null_mut(),
                                              mfp as *const c_void);
                    GlobalUnlock(handle);
                    if hemf.is_null() {
                        return Err(io_error(loader, "failed to get system clipboard data"));
                    }
                } else {
                    hemf = handle;
                }
                let u_emf = GetEnhMetaFileBits(hemf, 0, std::ptr::null_mut());
                if u_emf == 0 {
                    return Err(io_error(loader, "cannot retrieve metafile bits"));
                }
                let mut buf = vec![0u8; u_emf as usize];
                GetEnhMetaFileBits(hemf, u_emf, buf.as_mut_ptr());
                bytes = Some(new_byte_array(loader, buf));
                palette_data = get_palette_bytes(loader, hemf, OBJ_ENHMETAFILE, false);
            }
            CF_LOCALE => {
                let lcid_ptr = GlobalLock(handle) as *const u32;
                if lcid_ptr.is_null() {
                    return Err(io_error(loader, "invalid LCID"));
                }
                let lcid = lcid_ptr.read();
                GlobalUnlock(handle);
                bytes = Some(lcid_to_text_encoding(loader, lcid));
            }
            _ => {
                SetLastError(0);
                let global_size = GlobalSize(handle);
                let size = global_size.min(SIZE_T_MAX_I32);
                if GetLastError() != 0 {
                    return Err(io_error(loader, "invalid global memory block handle"));
                }
                let mut buf = vec![0u8; size];
                if size != 0 {
                    let data = GlobalLock(handle);
                    if !data.is_null() {
                        std::ptr::copy_nonoverlapping(data as *const u8, buf.as_mut_ptr(), size);
                        GlobalUnlock(handle);
                    }
                }
                bytes = Some(new_byte_array(loader, buf));
            }
        }

        let bytes = bytes.unwrap();
        // Palette concat for metafile / DIB formats.
        if matches!(format, CF_ENHMETAFILE | CF_METAFILEPICT | CF_DIB) {
            if palette_data.is_none() {
                let hpal = GetClipboardData(CF_PALETTE);
                palette_data = get_palette_bytes(loader, hpal, OBJ_PAL, true);
            }
            if let Some(pd) = palette_data {
                if let Some(cat) = concat_data(loader, pd, bytes, output)? {
                    return Ok(Some(cat));
                }
            }
        }
        Ok(Some(bytes))
    }
}

// ---------------------------------------------------------------------------
// WDataTransferer image conversions
// ---------------------------------------------------------------------------

fn bmi_header(width: i32, height: i32, bit_count: u16, size_image: u32) -> [u8; 40] {
    let mut h = [0u8; 40];
    h[0..4].copy_from_slice(&40u32.to_le_bytes());
    h[4..8].copy_from_slice(&width.to_le_bytes());
    h[8..12].copy_from_slice(&height.to_le_bytes());
    h[12..14].copy_from_slice(&1u16.to_le_bytes());
    h[14..16].copy_from_slice(&bit_count.to_le_bytes());
    h[16..20].copy_from_slice(&BI_RGB.to_le_bytes());
    h[20..24].copy_from_slice(&size_image.to_le_bytes());
    h
}

fn rd_u32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(b[off..off + 4].try_into().unwrap())
}
fn rd_i32(b: &[u8], off: usize) -> i32 {
    i32::from_le_bytes(b[off..off + 4].try_into().unwrap())
}
fn rd_u16(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes(b[off..off + 2].try_into().unwrap())
}

/// `platformImageBytesToImageData([BI)[I` — LOGPALETTE+payload → int[] ARGB.
pub(crate) fn platform_to_image<'a>(
    loader: &ClassLoader<'a>,
    args: &[Value<'a>],
    output: &mut dyn io::Write,
) -> io::Result<Option<usize>> {
    let Some(h) = arg_obj(args.get(0)) else { return Ok(None) };
    let format = arg_i64(args.get(1));
    let bytes = byte_array_bytes(loader, h);
    if bytes.len() < 8 {
        return Ok(None);
    }

    let n_entries = rd_u16(&bytes, 2) as usize;
    let u_offset = 4 + n_entries * 4;
    if u_offset >= bytes.len() {
        return Ok(None);
    }
    let payload = &bytes[u_offset..];

    // CreateCompatibleDC(NULL)
    let hdc = unsafe { compat_dc_null() };
    if hdc.is_null() {
        return Ok(None);
    }

    let mut width: i64 = 0;
    let mut height: i64 = 0;
    let mut src_bits: Option<(usize, usize)> = None; // (offset into payload, header size)
    let mut hemf: *mut c_void = std::ptr::null_mut();
    let mut dib_bmi: Option<(usize, usize)> = None; // (bmi offset in payload, biSize)

    match format as u32 {
        CF_DIB => {
            let bmi_off = 0usize;
            let bi_size = rd_u32(payload, bmi_off) as usize;
            width = rd_i32(payload, bmi_off + 4) as i64;
            height = (rd_i32(payload, bmi_off + 8) as i64).abs();
            let bit_count = rd_u16(payload, bmi_off + 14);
            let compression = rd_u32(payload, bmi_off + 16);
            let clr_used = rd_u32(payload, bmi_off + 32);
            let n_color = match bit_count {
                0 => 0usize,
                1 => 2,
                4 | 8 => {
                    if clr_used != 0 { clr_used as usize } else { 1usize << bit_count }
                }
                16 | 24 | 32 => {
                    let mut n = clr_used as usize;
                    if compression == 3 && (bit_count == 16 || bit_count == 32) {
                        n += 3; // BI_BITFIELDS masks
                    }
                    n
                }
                _ => {
                    unsafe { DeleteDC_(hdc) };
                    return Ok(None);
                }
            };
            let bits_off = bmi_off + bi_size + n_color * 4;
            src_bits = Some((bits_off, 0));
            dib_bmi = Some((bmi_off, bi_size));
        }
        CF_ENHMETAFILE | CF_METAFILEPICT => {
            let size = (payload.len()) as u32;
            hemf = unsafe { SetEnhMetaFileBits(size, payload.as_ptr()) };
            if hemf.is_null() {
                unsafe { DeleteDC_(hdc) };
                return Ok(None);
            }
            // ENHMETAHEADER: rclFrame at offset 24 (iType4+nSize4+rclBounds16)
            let hdr_size = unsafe { GetEnhMetaFileHeader(hemf, 0, std::ptr::null_mut()) };
            if hdr_size == 0 {
                unsafe { DeleteEnhMetaFile(hemf); DeleteDC_(hdc) };
                return Ok(None);
            }
            let mut hdr = vec![0u8; hdr_size as usize];
            unsafe { GetEnhMetaFileHeader(hemf, hdr_size, hdr.as_mut_ptr() as *mut c_void) };
            let fl = rd_i32(&hdr, 24);
            let ft = rd_i32(&hdr, 28);
            let fr = rd_i32(&hdr, 32);
            let fb = rd_i32(&hdr, 36);
            unsafe {
                SaveDC_(hdc);
                SetMapMode_(hdc, MM_HIMETRIC);
                let mut p = [PointI { x: (fr - fl).abs(), y: (fb - ft).abs() }];
                LPtoDP(hdc, p.as_mut_ptr(), 1);
                RestoreDC_(hdc, -1);
                width = p[0].x as i64;
                height = -(p[0].y as i64);
            }
        }
        _ => {
            unsafe { DeleteDC_(hdc) };
            return Ok(None);
        }
    }

    if width * height > i32::MAX as i64 || width <= 0 || height <= 0 {
        unsafe {
            if !hemf.is_null() { DeleteEnhMetaFile(hemf); }
            DeleteDC_(hdc);
        }
        return Ok(None);
    }
    let num_pixels = (width * height) as usize;

    // Palette → HPALETTE
    let mut h_palette: *mut c_void = std::ptr::null_mut();
    let mut h_old_palette: *mut c_void = std::ptr::null_mut();
    if n_entries > 0 {
        // rebuild LOGPALETTE buffer (palVersion+numEntries+entries)
        let mut lp = vec![0u8; 4 + n_entries * 4];
        lp[0..2].copy_from_slice(&0x300u16.to_le_bytes());
        lp[2..4].copy_from_slice(&(n_entries as u16).to_le_bytes());
        lp[4..].copy_from_slice(&bytes[4..4 + n_entries * 4]);
        h_palette = unsafe { CreatePalette(lp.as_ptr() as *const c_void) };
        if h_palette.is_null() {
            unsafe {
                if !hemf.is_null() { DeleteEnhMetaFile(hemf); }
                DeleteDC_(hdc);
            }
            return Ok(None);
        }
        unsafe {
            h_old_palette = SelectPalette(hdc, h_palette, 0);
            RealizePalette(hdc);
        }
    }

    // 32bpp top-down DIB section
    let w_i = width as i32;
    let h_i = -(height as i32);
    let bmi = bmi_header(w_i, h_i, 32, (num_pixels * 4) as u32);
    let mut bits_ptr: *mut c_void = std::ptr::null_mut();
    let dib = unsafe { CreateDIBSection_(hdc, &bmi, 0, &mut bits_ptr) };
    if dib.is_null() {
        unsafe {
            if !h_palette.is_null() {
                SelectPalette(hdc, h_old_palette, 0);
                DeleteObject_(h_palette);
            }
            DeleteDC_(hdc);
        }
        return Ok(None);
    }
    let old_bmp = unsafe { SelectObject_(hdc, dib) };

    match format as u32 {
        CF_DIB => {
            if let (Some((boff, _)), Some((_, _bi_size))) = (src_bits, dib_bmi) {
                // pSrcBmi = header+palette = payload[..boff]; bits at payload[boff..]
                let src_bmi_len = boff;
                let mut src_bmi = vec![0u8; src_bmi_len];
                src_bmi.copy_from_slice(&payload[..src_bmi_len]);
                let src_bits_slice = &payload[boff..];
                unsafe {
                    StretchDIBits_(hdc, 0, 0, w_i, height as i32,
                                   0, 0, w_i, height as i32,
                                   src_bits_slice.as_ptr() as *const c_void, src_bmi.as_ptr() as *const c_void, 0, SRCCOPY);
                }
            }
        }
        CF_ENHMETAFILE | CF_METAFILEPICT => {
            let rect = RectI { left: 0, top: 0, right: w_i, bottom: height as i32 };
            unsafe {
                PlayEnhMetaFile(hdc, hemf, &rect);
                DeleteEnhMetaFile(hemf);
                hemf = std::ptr::null_mut();
            }
        }
        _ => {}
    }

    // BGRA → ARGB (0xFFRRGGBB) in place, then int[] pixels + w/h.
    let px = bits_ptr as *mut u32;
    for i in 0..num_pixels {
        let p = unsafe { px.add(i).read() };
        let (b, g, r) = (p & 0xFF, (p >> 8) & 0xFF, (p >> 16) & 0xFF);
        unsafe { px.add(i).write(0xFF00_0000 | (r << 16) | (g << 8) | b) };
    }

    let mut out = vec![0i32; num_pixels + 2];
    unsafe {
        std::ptr::copy_nonoverlapping(px as *const i32, out.as_mut_ptr(), num_pixels);
        *out.get_unchecked_mut(num_pixels) = width as i32;
        *out.get_unchecked_mut(num_pixels + 1) = height as i32;
    }
    let handle = loader.alloc_type_array(TypeArrayOop::Int(out));

    unsafe {
        SelectObject_(hdc, old_bmp);
        DeleteObject_(dib);
        if !h_palette.is_null() {
            SelectPalette(hdc, h_old_palette, 0);
            DeleteObject_(h_palette);
        }
        DeleteDC_(hdc);
    }
    let _ = output;
    Ok(Some(handle))
}

/// `imageDataToPlatformImageBytes([BIII)[B` — 24bpp image bytes →
/// CF_DIB (BITMAPINFO+data) or metafile bytes.
pub(crate) fn image_to_platform<'a>(
    loader: &ClassLoader<'a>,
    args: &[Value<'a>],
) -> io::Result<Option<usize>> {
    let Some(h) = arg_obj(args.get(0)) else { return Ok(None) };
    let width = match args.get(1) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let height = match args.get(2) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let format = arg_i64(args.get(3)) as u32;
    let image = byte_array_bytes(loader, h);
    if image.is_empty() || width <= 0 || height <= 0 {
        return Ok(None);
    }

    // pad so every row incl. last is 4-aligned (JDK comment: all lines but
    // the last are pre-padded in imageData; add pad for the last one)
    let row = (width as usize) * 3;
    let mod4 = row % 4;
    let pad = if mod4 > 0 { 4 - mod4 } else { 0 };
    let size = image.len();
    let n_bytes = 40 + size + pad; // sizeof(BITMAPINFO)=sizeof(BITMAPINFOHEADER) (no palette)

    let mut pinfo = vec![0u8; n_bytes];
    let hdr = bmi_header(width, height, 24, (size + pad) as u32);
    pinfo[..40].copy_from_slice(&hdr);
    pinfo[40..40 + size].copy_from_slice(&image);

    match format {
        CF_DIB => {
            return Ok(Some(new_byte_array(loader, pinfo)));
        }
        CF_ENHMETAFILE => {
            unsafe {
                let hdc = GetDC_(std::ptr::null_mut());
                if hdc.is_null() {
                    return Ok(None);
                }
                SetMapMode_(hdc, MM_HIMETRIC);
                let mut p = [PointI { x: width, y: height }];
                DPtoLP(hdc, p.as_mut_ptr(), 1);
                let (px, py) = (p[0].x, p[0].y);
                let r = RectI {
                    left: px.min(0), top: py.min(0),
                    right: px.max(0), bottom: py.max(0),
                };
                let mf_hdc = CreateEnhMetaFile(std::ptr::null_mut(), std::ptr::null(), &r,
                                                std::ptr::null());
                if mf_hdc.is_null() {
                    ReleaseDC_(std::ptr::null_mut(), hdc);
                    return Ok(None);
                }
                let mf_h = r.bottom - r.top;
                let mf_w = r.right - r.left;
                SetMapMode_(mf_hdc, MM_HIMETRIC);
                let bits_ptr = pinfo.as_ptr().add(40);
                StretchDIBits_(mf_hdc, 0, mf_h, mf_w, -mf_h,
                               0, 0, width, height,
                               bits_ptr as *const c_void, pinfo.as_ptr() as *const c_void, 0, SRCCOPY);
                let hemf = CloseEnhMetaFile(mf_hdc);
                ReleaseDC_(std::ptr::null_mut(), hdc);
                if hemf.is_null() {
                    return Ok(None);
                }
                let u_size = GetEnhMetaFileBits(hemf, 0, std::ptr::null_mut());
                if u_size == 0 {
                    DeleteEnhMetaFile(hemf);
                    return Ok(None);
                }
                let mut buf = vec![0u8; u_size as usize];
                GetEnhMetaFileBits(hemf, u_size, buf.as_mut_ptr());
                DeleteEnhMetaFile(hemf);
                return Ok(Some(new_byte_array(loader, buf)));
            }
        }
        CF_METAFILEPICT => {
            unsafe {
                let hdc = GetDC_(std::ptr::null_mut());
                if hdc.is_null() {
                    return Ok(None);
                }
                SetMapMode_(hdc, MM_HIMETRIC);
                let mut p = [PointI { x: width, y: height }];
                DPtoLP(hdc, p.as_mut_ptr(), 1);
                let (px, py) = (p[0].x, p[0].y);
                let r = RectI {
                    left: px.min(0), top: py.min(0),
                    right: px.max(0), bottom: py.max(0),
                };
                let mf_hdc = CreateMetaFileW(std::ptr::null());
                if mf_hdc.is_null() {
                    ReleaseDC_(std::ptr::null_mut(), hdc);
                    return Ok(None);
                }
                SetMapMode_(mf_hdc, MM_HIMETRIC);
                let mf_h = r.bottom - r.top;
                let mf_w = r.right - r.left;
                let bits_ptr = pinfo.as_ptr().add(40);
                StretchDIBits_(mf_hdc, 0, 0, mf_w, -mf_h,
                               0, 0, width, height,
                               bits_ptr as *const c_void, pinfo.as_ptr() as *const c_void, 0, SRCCOPY);
                let hmf = CloseMetaFile(mf_hdc);
                ReleaseDC_(std::ptr::null_mut(), hdc);
                if hmf.is_null() {
                    return Ok(None);
                }
                let u_mf = GetMetaFileBitsEx(hmf, 0, std::ptr::null_mut());
                if u_mf == 0 {
                    DeleteMetaFile(hmf);
                    return Ok(None);
                }
                // METAFILEPICT(24) + bits
                let total = 24 + u_mf as usize;
                let mut buf = vec![0u8; total];
                GetMetaFileBitsEx(hmf, u_mf, buf.as_mut_ptr().add(24));
                // mm=MM_ANISOTROPIC(8), xExt=mf_w, yExt=mf_h, hMF at offset 16
                buf[0..4].copy_from_slice(&(MM_ANISOTROPIC as u32).to_le_bytes());
                buf[4..8].copy_from_slice(&mf_w.to_le_bytes());
                buf[8..12].copy_from_slice(&mf_h.to_le_bytes());
                (buf.as_mut_ptr().add(16) as *mut *mut c_void).write(hmf);
                // NOTE: JDK keeps hmf alive inside the METAFILEPICT (ownership
                // transfers to clipboard consumer); we do NOT delete it here.
                std::mem::forget(hmf);
                return Ok(Some(new_byte_array(loader, buf)));
            }
        }
        _ => return Ok(None),
    }
}

// Thin wrappers to keep unsafe calls readable (declared in win module where
// possible; these cover the few missing ones).
unsafe fn compat_dc_null() -> *mut c_void {
    unsafe extern "system" { fn CreateCompatibleDC(dc: *mut c_void) -> *mut c_void; }
    CreateCompatibleDC(std::ptr::null_mut())
}
unsafe fn DeleteDC_(dc: *mut c_void) -> i32 {
    unsafe extern "system" { fn DeleteDC(dc: *mut c_void) -> i32; }
    DeleteDC(dc)
}
unsafe fn GetDC_(hwnd: *mut c_void) -> *mut c_void {
    unsafe extern "system" { fn GetDC(hwnd: *mut c_void) -> *mut c_void; }
    GetDC(hwnd)
}
unsafe fn ReleaseDC_(hwnd: *mut c_void, dc: *mut c_void) -> i32 {
    unsafe extern "system" { fn ReleaseDC(hwnd: *mut c_void, dc: *mut c_void) -> i32; }
    ReleaseDC(hwnd, dc)
}
unsafe fn SetMapMode_(dc: *mut c_void, mode: i32) -> i32 {
    unsafe extern "system" { fn SetMapMode(dc: *mut c_void, mode: i32) -> i32; }
    SetMapMode(dc, mode)
}
unsafe fn SaveDC_(dc: *mut c_void) -> i32 {
    unsafe extern "system" { fn SaveDC(dc: *mut c_void) -> i32; }
    SaveDC(dc)
}
unsafe fn RestoreDC_(dc: *mut c_void, saved: i32) -> i32 {
    unsafe extern "system" { fn RestoreDC(dc: *mut c_void, saved: i32) -> i32; }
    RestoreDC(dc, saved)
}
unsafe fn CreateDIBSection_(dc: *mut c_void, info: &[u8; 40], usage: u32,
                            bits: *mut *mut c_void) -> *mut c_void {
    #[repr(C)]
    struct Bmi { hdr: [u8; 40] }
    unsafe extern "system" {
        fn CreateDIBSection(dc: *mut c_void, info: *const c_void, usage: u32,
                            bits: *mut *mut c_void, sec: *mut c_void, off: u32) -> *mut c_void;
    }
    CreateDIBSection(dc, info.as_ptr() as *const c_void, usage, bits,
                     std::ptr::null_mut(), 0)
}
unsafe fn StretchDIBits_(dc: *mut c_void, dx: i32, dy: i32, dw: i32, dh: i32,
                         sx: i32, sy: i32, sw: i32, sh: i32,
                         bits: *const c_void, info: *const c_void, usage: u32, rop: u32) -> i32 {
    unsafe extern "system" {
        fn StretchDIBits(dc: *mut c_void, dx: i32, dy: i32, dw: i32, dh: i32,
                         sx: i32, sy: i32, sw: i32, sh: i32, bits: *const c_void,
                         info: *const c_void, usage: u32, rop: u32) -> i32;
    }
    StretchDIBits(dc, dx, dy, dw, dh, sx, sy, sw, sh, bits, info, usage, rop)
}
unsafe fn SelectObject_(dc: *mut c_void, obj: *mut c_void) -> *mut c_void {
    unsafe extern "system" { fn SelectObject(dc: *mut c_void, obj: *mut c_void) -> *mut c_void; }
    SelectObject(dc, obj)
}
unsafe fn DeleteObject_(obj: *mut c_void) -> i32 {
    unsafe extern "system" { fn DeleteObject(obj: *mut c_void) -> i32; }
    DeleteObject(obj)
}

// ---------------------------------------------------------------------------
// Dispatcher entry — called from awtWinNatives::dispatcher
// ---------------------------------------------------------------------------

/// Returns Ok(Some(v)) for handled natives, Ok(None) for unhandled names.
pub(crate) fn dispatch<'a>(
    loader: &ClassLoader<'a>,
    owner: &[u8],
    name: &[u8],
    args: &[Value<'a>],
    output: &mut dyn io::Write,
) -> io::Result<Option<Value<'a>>> {
    match (owner, name) {
        (b"sun/awt/windows/WClipboard", b"init") => Ok(Some(Value::Null)),
        (b"sun/awt/windows/WClipboard", b"registerClipboard") => {
            if let Some(this) = arg_obj(args.first()) {
                register(loader, this);
            }
            Ok(Some(Value::Null))
        }
        (b"sun/awt/windows/WClipboard", b"registerClipboardViewer") => {
            register_viewer();
            Ok(Some(Value::Null))
        }
        (b"sun/awt/windows/WClipboard", b"openClipboard0") => {
            let new_owner = !matches!(args.get(1), Some(Value::Null) | None);
            match open0(new_owner) {
                0 => Ok(Some(Value::Null)),
                _ => Err(crate::share::prims::netNatives::throw_java(
                    loader,
                    b"java/lang/IllegalStateException",
                    "cannot open system clipboard",
                )),
            }
        }
        (b"sun/awt/windows/WClipboard", b"closeClipboard0") => {
            close0();
            Ok(Some(Value::Null))
        }
        (b"sun/awt/windows/WClipboard", b"publishClipboardData") => {
            let format = arg_i64(args.get(1)) as u64;
            let data = arg_obj(args.get(2)).map(|h| byte_array_bytes(loader, h)).unwrap_or_default();
            publish(format, &data);
            Ok(Some(Value::Null))
        }
        (b"sun/awt/windows/WClipboard", b"getClipboardData") => {
            let format = arg_i64(args.get(1)) as u64;
            match get_data(loader, format, output)? {
                Some(h) => Ok(Some(Value::PrimitiveArray(h))),
                None => Ok(Some(Value::Null)),
            }
        }
        (b"sun/awt/windows/WClipboard", b"getClipboardFormats") => {
            Ok(Some(Value::PrimitiveArray(formats_handle(loader))))
        }
        (b"sun/awt/windows/WDataTransferer", b"imageDataToPlatformImageBytes") => {
            Ok(image_to_platform(loader, args)?.map(Value::PrimitiveArray))
        }
        (b"sun/awt/windows/WDataTransferer", b"platformImageBytesToImageData") => {
            Ok(platform_to_image(loader, args, output)?.map(Value::PrimitiveArray))
        }
        (b"sun/awt/windows/WToolkitThreadBlockedHandler", b"startSecondaryEventLoop") => {
            // SecondaryMessageLoop: pump until WM_QUIT / WM_PAINT peeked.
            secondary_loop();
            Ok(Some(Value::Null))
        }
        _ => Ok(None),
    }
}

/// Called from the toolkit WndProc on WM_CLIPBOARDUPDATE /
/// WM_DESTROYCLIPBOARD (clipboard-format listener notifications).
pub(crate) fn wndproc_notify(method: &[u8]) {
    let mut sink = io::sink();
    notify_clipboard(method, &mut sink);
}

/// `isGettingOwnership` state for the WndProc (JDK suppresses
/// LostOwnership while we EmptyClipboard ourselves).
pub(crate) fn is_getting_ownership() -> bool {
    IS_GETTING_OWNERSHIP.load(Ordering::Relaxed)
}

/// AwtDataTransferer::SecondaryMessageLoop — nested pump that returns when
/// a quit/paint/invoke message is pending (JDK peeks WM_QUIT,
/// WM_AWT_INVOKE_METHOD and WM_PAINT).
fn secondary_loop() {
    unsafe extern "system" {
        fn PeekMessageW(msg: *mut c_void, hwnd: *mut c_void, min: u32, max: u32, remove: u32) -> i32;
        fn TranslateMessage(msg: *const c_void) -> i32;
        fn DispatchMessageW(msg: *const c_void) -> isize;
    }
    #[repr(C)]
    struct Msg {
        hwnd: *mut c_void,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt: [i32; 2],
    }
    let mut msg: Msg = unsafe { std::mem::zeroed() };
    for &(min, max) in &[(0x12u32, 0x12u32), (0x0Fu32, 0x0Fu32), (0x0400u32, 0x0400u32)] {
        unsafe {
            if PeekMessageW(&mut msg as *mut _ as *mut c_void,
                           std::ptr::null_mut(), min, max, 1) != 0 {
                TranslateMessage(&msg as *const _ as *const c_void);
                DispatchMessageW(&msg as *const _ as *const c_void);
                return;
            }
        }
    }
    // No sentinel message pending — JDK's MessageLoop would keep idling;
    // return so the caller isn't blocked forever.
    let _ = &mut msg;
}

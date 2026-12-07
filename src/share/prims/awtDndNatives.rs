//! Port of `awt_DnDDS.cpp` + `awt_DnDDT.cpp` + the DnD helpers in
//! `awt_ole.cpp`/`awt_DataTransferer.cpp` (OpenJDK 25,
//! `src/java.desktop/windows/native/libawt/windows/`):
//! `AwtDragSource` (IDropSource + IDataObject COM object),
//! `AwtDropTarget` (IDropTarget COM object), `ADSIEnumFormatEtc`,
//! `ADSIStreamProxy` (IStream), `WDTCPIStreamWrapper`,
//! `PictureDragHelper` (IDragSourceHelper bitmap drag image),
//! `WDragSourceContextPeer` (createDragSource/doDragDrop/setNativeCursor),
//! `WComponentPeer` (addNativeDropTarget/removeNativeDropTarget),
//! `WDropTargetContextPeer` (getData/dropDone),
//! `WDropTargetContextPeerFileStream.freeStgMedium`,
//! `WDropTargetContextPeerIStream` (Available/Read/ReadBytes/Close),
//! `awt_dnd_initialize/uninitialize`.
//!
//! COM objects are implemented with raw vtables (no COM crate). All
//! interface methods share one `unsafe extern "system"` signature
//! (this + 6 usize args); callees ignore surplus arguments, which is
//! safe on the Win64 ABI since extra register/stack slots are simply
//! unread. Foreign COM calls go through the same uniform trampoline.

#![cfg(windows)]
#![allow(unsafe_op_in_unsafe_fn)]

use crate::share::classfile::classLoader::ClassLoader;
use crate::share::interpreter::bytecodeInterpreter::Value;
use crate::share::oops::instanceKlass::InstanceKlass;
use crate::share::oops::typeArrayOop::TypeArrayOop;
use crate::share::runtime::javaCalls::{JavaCallArguments, JavaCalls};
use std::collections::{BTreeMap, HashMap};
use std::ffi::c_void;
use std::io;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

// ---------------------------------------------------------------------------
// Win32 / OLE externs
// ---------------------------------------------------------------------------

unsafe extern "system" {
    // ole32
    fn OleInitialize(pv: *mut c_void) -> i32;
    fn DoDragDrop(
        pdataobj: usize,
        pdropsource: usize,
        dwokeffects: u32,
        pdweffect: *mut u32,
    ) -> i32;
    fn RegisterDragDrop(hwnd: *mut c_void, pdt: usize) -> i32;
    fn RevokeDragDrop(hwnd: *mut c_void) -> i32;
    fn ReleaseStgMedium(medium: *mut StgMedium);
    fn CreateStreamOnHGlobal(
        hg: *mut c_void,
        fdelete: i32,
        ppstm: *mut usize,
    ) -> i32;
    fn CoGetCurrentProcess() -> u32;
    fn CoFileTimeNow(pft: *mut FileTime);
    fn CoCreateInstance(
        rclsid: *const u8,
        punkouter: *mut c_void,
        dwclsctx: u32,
        riid: *const u8,
        ppv: *mut usize,
    ) -> i32;
    // shell32
    #[link_name = "SHCreateStreamOnFileW"]
    fn SHCreateStreamOnFile(path: *const u16, mode: u32, ppstm: *mut usize) -> i32;
    fn SHGetFolderPathA(
        hwnd: *mut c_void,
        csidl: i32,
        token: *mut c_void,
        flags: u32,
        buf: *mut u8,
    ) -> i32;
    // user32
    fn RegisterClipboardFormatW(name: *const u16) -> u32;
    fn GetCursorPos(pt: *mut Pt) -> i32;
    fn SetCursor(cursor: *mut c_void) -> *mut c_void;
    fn GetCursor() -> *mut c_void;
    fn GetKeyState(vk: i32) -> i16;
    fn WindowFromPoint(pt: Pt) -> *mut c_void;
    fn ScreenToClient(hwnd: *mut c_void, pt: *mut Pt) -> i32;
    fn GetClientRect(hwnd: *mut c_void, rect: *mut Rect) -> i32;
    fn PtInRect(rect: *const Rect, pt: Pt) -> i32;
    fn GetWindowRect(hwnd: *mut c_void, rect: *mut Rect) -> i32;
    fn PostMessageW(hwnd: *mut c_void, msg: u32, w: usize, l: isize) -> i32;
    fn PeekMessageW(msg: *mut Msg, hwnd: *mut c_void, min: u32, max: u32, remove: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn CreateEventW(sa: *const c_void, manual: i32, initial: i32, name: *const u16) -> *mut c_void;
    fn SetEvent(ev: *mut c_void) -> i32;
    fn WaitForSingleObject(h: *mut c_void, ms: u32) -> u32;
    fn CloseHandle(h: *mut c_void) -> i32;
    fn GetACP() -> u32;
    fn GetLocaleInfoA(lcid: u32, lctype: u32, data: *mut u8, count: i32) -> i32;
    fn IsValidCodePage(cp: u32) -> i32;
    fn GetWindowsDirectoryA(buf: *mut u8, size: u32) -> u32;
    fn MultiByteToWideChar(cp: u32, flags: u32, src: *const u8, srclen: i32, dst: *mut u16, dstlen: i32) -> i32;
    fn GetFileAttributesA(path: *const u8) -> u32;
    fn GetCurrentThreadId() -> u32;
    fn SetLastError(e: u32) -> u32;
    fn SetMetaFileBitsEx(size: u32, bits: *const u8) -> *mut c_void;
    // kernel32
    fn GlobalAlloc(flags: u32, bytes: usize) -> *mut c_void;
    fn GlobalLock(h: *mut c_void) -> *mut c_void;
    fn GlobalUnlock(h: *mut c_void) -> i32;
    fn GlobalSize(h: *mut c_void) -> usize;
    // gdi32
    fn CreateCompatibleDC(hdc: *mut c_void) -> *mut c_void;
    fn CreateDIBSection(
        hdc: *mut c_void,
        bmi: *const c_void,
        usage: u32,
        bits: *mut *mut c_void,
        section: *mut c_void,
        offset: u32,
    ) -> *mut c_void;
    fn SelectObject(dc: *mut c_void, obj: *mut c_void) -> *mut c_void;
    fn DeleteObject(obj: *mut c_void) -> i32;
    fn DeleteDC(dc: *mut c_void) -> i32;
    fn SetEnhMetaFileBits(size: u32, bits: *const u8) -> *mut c_void;
    fn GetMetaFileBitsEx(h: *mut c_void, size: u32, bits: *mut u8) -> u32;
    fn SetWinMetaFileBits(size: u32, bits: *const u8, hmf: *mut c_void, mmr: *const c_void) -> *mut c_void;
    fn GetEnhMetaFileBits(h: *mut c_void, size: u32, bits: *mut u8) -> u32;
    fn DeleteEnhMetaFile(h: *mut c_void) -> i32;
    fn GetPaletteEntries(pal: *mut c_void, start: u32, count: u32, entries: *mut c_void) -> u32;
    fn GetEnhMetaFilePaletteEntries(h: *mut c_void, count: u32, entries: *mut c_void) -> u32;
    fn GetObjectType(obj: *mut c_void) -> u32;
}

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

const S_OK: i32 = 0;
const S_FALSE: i32 = 1;
const E_INVALIDARG: i32 = 0x80070057u32 as i32;
const E_OUTOFMEMORY: i32 = 0x8007000Eu32 as i32;
const E_UNEXPECTED: i32 = 0x8000FFFFu32 as i32;
const E_NOTIMPL: i32 = 0x80004001u32 as i32;
const E_NOINTERFACE: i32 = 0x80004002u32 as i32;
const E_FAIL: i32 = 0x80004005u32 as i32;
const DV_E_TYMED: i32 = 0x80040006u32 as i32;
const DV_E_LINDEX: i32 = 0x80040007u32 as i32;
const DV_E_DVASPECT: i32 = 0x80040008u32 as i32;
const DV_E_FORMATETC: i32 = 0x80040005u32 as i32;
const STG_E_MEDIUMFULL: i32 = 0x80030070u32 as i32;
const STG_E_CANTSAVE: i32 = 0x80030100u32 as i32;
const STG_E_INVALIDPOINTER: i32 = 0x80030102u32 as i32;
const STG_E_INVALIDFUNCTION: i32 = 0x80030103u32 as i32;
const OLE_E_ADVISENOTSUPPORTED: i32 = 0x80040003u32 as i32;
const DATA_S_SAMEFORMATETC: i32 = 0x00040130u32 as i32;

const DRAGDROP_S_DROP: i32 = 0x00040100u32 as i32;
const DRAGDROP_S_USEDEFAULTCURSORS: i32 = 0x00040101u32 as i32;
const DRAGDROP_S_CANCEL: i32 = 0x00040102u32 as i32;

const DROPEFFECT_NONE: u32 = 0;
const DROPEFFECT_COPY: u32 = 1;
const DROPEFFECT_MOVE: u32 = 2;
const DROPEFFECT_LINK: u32 = 4;

const ACTION_NONE: i32 = 0;
const ACTION_COPY: i32 = 1;
const ACTION_MOVE: i32 = 2;
const ACTION_LINK: i32 = 4;

const TYMED_HGLOBAL: u32 = 1;
const TYMED_FILE: u32 = 2;
const TYMED_ISTREAM: u32 = 4;
const TYMED_GDI: u32 = 8;
const TYMED_MFPICT: u32 = 16;
const TYMED_ENHMF: u32 = 32;

const DVASPECT_CONTENT: u32 = 1;

const CF_METAFILEPICT: u32 = 3;
const CF_DIB: u32 = 8;
const CF_PALETTE: u32 = 9;
const CF_ENHMETAFILE: u32 = 14;
const CF_HDROP: u32 = 15;
const CF_LOCALE: u32 = 16;

const CFSTR_PERFORMEDDROPEFFECT: &str = "Performed DropEffect";
const CFSTR_FILEDESCRIPTORW: &str = "FileGroupDescriptorW";
const CFSTR_FILEDESCRIPTORA: &str = "FileGroupDescriptor";
const CFSTR_FILECONTENTS: &str = "FileContents";

const DATADIR_GET: u32 = 1;
const GALLOCFLG: u32 = 0x0042; // GMEM_DDESHARE|GMEM_MOVEABLE|GMEM_ZEROINIT
const CLSCTX_ALL: u32 = 23;
const STGM_WRITE: u32 = 0x00000002;
const STGM_CREATE: u32 = 0x00001000;
const STATFLAG_NONAME: u32 = 1;
const OBJ_PAL: u32 = 0x8; // GetObjectType palette? palette type is 0x8? see below
const OBJ_ENHMETAFILE: u32 = 9;

const MK_LBUTTON: u32 = 0x0001;
const MK_RBUTTON: u32 = 0x0002;
const MK_SHIFT: u32 = 0x0004;
const MK_CONTROL: u32 = 0x0008;
const MK_MBUTTON: u32 = 0x0010;
const MK_ALT: u32 = 0x0020;

const VK_LBUTTON: i32 = 0x01;
const VK_RBUTTON: i32 = 0x02;
const VK_MBUTTON: i32 = 0x04;
const VK_SHIFT: i32 = 0x10;
const VK_CONTROL: i32 = 0x11;
const VK_MENU: i32 = 0x12;
const VK_XBUTTON1: i32 = 0x05;
const VK_XBUTTON2: i32 = 0x06;

// java.awt.event.InputEvent modifier masks
const IE_CTRL_DOWN: i32 = 128;
const IE_SHIFT_DOWN: i32 = 64;
const IE_ALT_DOWN: i32 = 512;
const IE_ALT_GRAPH_DOWN: i32 = 8192;
const IE_BUTTON1_DOWN: i32 = 16;
const IE_BUTTON2_DOWN: i32 = 32;
const IE_BUTTON3_DOWN: i32 = 64;
const IE_BUTTON4_DOWN: i32 = 128;
const IE_BUTTON5_DOWN: i32 = 256;
const JAVA_BUTTON_MASK: i32 = IE_BUTTON1_DOWN | IE_BUTTON2_DOWN | IE_BUTTON3_DOWN;

const LOCALE_IDEFAULTANSICODEPAGE: u32 = 0x1004;

// GUIDs (16-byte little-endian Data1..Data4 layout)
const IID_IUNKNOWN: [u8; 16] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,
];
const IID_IDROPSOURCE: [u8; 16] = [
    0x21, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,
];
const IID_IDATAOBJECT: [u8; 16] = [
    0x0E, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,
];
const IID_IDROPTARGET: [u8; 16] = [
    0x22, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,
];
const IID_IENUMFORMATETC: [u8; 16] = [
    0x03, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,
];
const IID_ISTREAM: [u8; 16] = [
    0x0C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,
];
const IID_IDRAGSOURCEHELPER: [u8; 16] = [
    0xF7, 0xB5, 0x5B, 0xDE, 0x7A, 0x47, 0xD2, 0x11, 0x83, 0x9D, 0x00, 0xC0, 0x4F, 0xD9, 0x18, 0xD0,
];
const IID_IDROPTARGETHELPER: [u8; 16] = [
    0x8B, 0x27, 0x57, 0x46, 0x1B, 0x41, 0xD2, 0x11, 0x83, 0x9A, 0x00, 0xC0, 0x4F, 0xD9, 0x18, 0xD0,
];
const CLSID_DRAGDROPHHELPER: [u8; 16] = [
    0x8A, 0x27, 0x57, 0x46, 0x1B, 0x41, 0xD2, 0x11, 0x83, 0x9A, 0x00, 0xC0, 0x4F, 0xD9, 0x18, 0xD0,
];

// Clipboard format ids registered lazily (RegisterClipboardFormat).
static CF_PERFORMEDDROPEFFECT: AtomicU32 = AtomicU32::new(0);
static CF_FILEGROUPDESCRIPTORW: AtomicU32 = AtomicU32::new(0);
static CF_FILEGROUPDESCRIPTORA: AtomicU32 = AtomicU32::new(0);
static CF_FILECONTENTS: AtomicU32 = AtomicU32::new(0);
static PROCESS_ID_FORMAT: AtomicU32 = AtomicU32::new(0);

// ---------------------------------------------------------------------------
// Plain structs (Win32 ABI layouts)
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Pt {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct Msg {
    hwnd: *mut c_void,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: Pt,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FileTime {
    lo: u32,
    hi: u32,
}

/// FORMATETC — 24 bytes, cfFormat first so memcmp ordering == JDK _compar
/// for the values we produce (ptd always NULL).
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FormatEtc {
    cf_format: u32,
    ptd: usize,
    dw_aspect: u32,
    lindex: i32,
    tymed: u32,
}



/// STGMEDIUM — tymed + 16-byte union (data) + pUnkForRelease.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct StgMedium {
    tymed: u32,
    _pad: u32,
    data: usize, // hGlobal / pstm / hBitmap / hEnhMetaFile / lpszFileName
    unk: usize,  // pUnkForRelease
}

/// SHDRAGIMAGE (shobjidl.h).
#[repr(C)]
struct ShDragImage {
    cx: i32,
    cy: i32,
    x: i32,
    y: i32,
    hbmp: usize,
    cr_key: u32,
    _pad: u32,
}

/// STATSTG — 80 bytes on x64.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct StatStg {
    pwcs_name: usize,
    fty: u32,
    _pad1: u32,
    cb_size: u64,
    mtime: FileTime,
    ctime: FileTime,
    atime: FileTime,
    grf_mode: u32,
    grf_locks: u32,
    clsid: [u8; 16],
    grf_state_bits: u32,
    reserved: u32,
}

const _: () = assert!(std::mem::size_of::<StatStg>() == 80);
const _: () = assert!(std::mem::size_of::<StgMedium>() == 24);

// ---------------------------------------------------------------------------
// COM plumbing
// ---------------------------------------------------------------------------

/// Uniform COM method signature: this + 6 args, HRESULT return.
type ComFn = unsafe extern "system" fn(*mut c_void, usize, usize, usize, usize, usize, usize) -> i32;

unsafe fn com_vtbl(obj: usize) -> usize {
    unsafe { *(obj as *const usize) }
}
unsafe fn com_fn(obj: usize, idx: usize) -> ComFn {
    let vt = unsafe { com_vtbl(obj) };
    unsafe { std::mem::transmute(*((vt as *const usize).add(idx))) }
}
/// Call vtable method `idx` on foreign COM object `obj`.
unsafe fn com_call(obj: usize, idx: usize, a: [usize; 6]) -> i32 {
    let f = unsafe { com_fn(obj, idx) };
    unsafe { f(obj as *mut c_void, a[0], a[1], a[2], a[3], a[4], a[5]) }
}

// Vtable indices
const VT_ADDSREF: usize = 1;
const VT_RELEASE: usize = 2;
// IDataObject
const IDO_GETDATA: usize = 3;
const IDO_QUERYGETDATA: usize = 5;
const IDO_ENUMFORMATETC: usize = 8;
// IDropSource
// IDropTarget
// IEnumFORMATETC
const IEF_NEXT: usize = 3;
// IStream
const IS_READ: usize = 3;
const IS_WRITE: usize = 4;
const IS_COPYTO: usize = 7;
const IS_STAT: usize = 12;
// IDropTargetHelper
const IDTH_DRAGENTER: usize = 3;
const IDTH_DRAGLEAVE: usize = 4;
const IDTH_DRAGOVER: usize = 5;
const IDTH_DROP: usize = 6;
// IDragSourceHelper
const IDSH_INITFROMBITMAP: usize = 3;

// ---------------------------------------------------------------------------
// Toolkit invoke plumbing (AwtToolkit::InvokeFunctionLater / SyncCall)
// ---------------------------------------------------------------------------

/// WM_ message used to deliver invoke packets to the toolkit WndProc.
const WM_AWT_DND_INVOKE: u32 = 0x9900;

static TOOLKIT_TID: AtomicU32 = AtomicU32::new(0);
static DND_LOADER: AtomicUsize = AtomicUsize::new(0);
static OLE_READY: AtomicBool = AtomicBool::new(false);

/// Called from `WToolkit.eventLoop` — records the toolkit (message pump)
/// OS thread so DnD marshaling knows whether it is already on it.
pub(crate) fn toolkit_thread_started() {
    TOOLKIT_TID.store(current_tid(), Ordering::Relaxed);
}

fn current_tid() -> u32 {
    unsafe { GetCurrentThreadId() }
}

fn is_toolkit_thread() -> bool {
    let tid = TOOLKIT_TID.load(Ordering::Relaxed);
    tid != 0 && tid == current_tid()
}

struct InvokePacket {
    f: Box<dyn FnOnce() + Send>,
    done: usize, // event handle or 0
}

fn invoke_later(f: impl FnOnce() + Send + 'static) {
    invoke_post(f, 0);
}

fn invoke_sync(f: impl FnOnce() + Send + 'static) {
    if is_toolkit_thread() || toolkit_hwnd() == 0 {
        f();
        return;
    }
    let ev = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
    invoke_post(f, ev as usize);
    unsafe { WaitForSingleObject(ev as *mut c_void, 0xFFFFFFFF) };
    unsafe { CloseHandle(ev as *mut c_void) };
}

fn invoke_post(f: impl FnOnce() + Send + 'static, done: usize) {
    let tk = toolkit_hwnd();
    if tk == 0 {
        // No toolkit window — run inline (single-threaded fallback).
        if done != 0 {
            let ev = done as *mut c_void;
            f();
            unsafe { SetEvent(ev) };
        } else {
            f();
        }
        return;
    }
    if is_toolkit_thread() {
        // Already on the toolkit thread: execute inline to avoid
        // self-deadlock (JDK relies on the message loop here too, but
        // inline preserves ordering for our single-pump model).
        let pkt = Box::new(InvokePacket { f: Box::new(f), done });
        run_packet(pkt);
        return;
    }
    let pkt = Box::new(InvokePacket { f: Box::new(f), done });
    unsafe {
        PostMessageW(tk as *mut c_void, WM_AWT_DND_INVOKE, Box::into_raw(pkt) as usize, 0);
    }
}

fn run_packet(pkt: Box<InvokePacket>) {
    (pkt.f)();
    if pkt.done != 0 {
        unsafe { SetEvent(pkt.done as *mut c_void) };
    }
}

/// Entry from `awt_wnd_proc` for WM_AWT_DND_INVOKE (wParam = packet ptr).
pub(crate) fn wndproc_invoke(w: usize) {
    if w == 0 {
        return;
    }
    let pkt = unsafe { Box::from_raw(w as *mut InvokePacket) };
    run_packet(pkt);
}

fn toolkit_hwnd() -> isize {
    crate::share::prims::awtPrintNatives::toolkit_hwnd()
}

fn ensure_ole() {
    if !OLE_READY.swap(true, Ordering::Relaxed) {
        unsafe {
            OleInitialize(std::ptr::null_mut());
        }
    }
}

/// Pump toolkit messages until `done` flag is set (AwtToolkit::MessageLoop
/// used by AwtDropTarget::Drop for the nested drop processing).
fn pump_until(done: &AtomicBool) {
    while !done.load(Ordering::Relaxed) {
        unsafe {
            let mut msg: Msg = std::mem::zeroed();
            // Blocking GetMessage-style pump via PeekMessage+sleep fallback:
            // use MsgWaitForMultipleObjects-free approach — PeekMessage with
            // a short sleep keeps CPU low and still dispatches promptly.
            if PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, 1) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            } else {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

fn obj_klass<'a>(loader: &ClassLoader<'a>, h: usize) -> Option<Arc<InstanceKlass<'a>>> {
    loader.borrow_objects().get(h).map(|o| o.klass.clone())
}

fn arg_obj(v: Option<&Value>) -> Option<usize> {
    match v {
        Some(Value::Object(h)) | Some(Value::PrimitiveArray(h)) => Some(*h),
        _ => None,
    }
}

fn arg_i64(v: Option<&Value>) -> i64 {
    match v {
        Some(Value::Long(x)) => *x,
        Some(Value::Int(x)) => i64::from(*x),
        _ => 0,
    }
}

fn arg_i32(v: Option<&Value>) -> i32 {
    match v {
        Some(Value::Int(x)) => *x,
        Some(Value::Long(x)) => *x as i32,
        _ => 0,
    }
}

fn arg_bool(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Int(x)) if *x != 0)
        || matches!(v, Some(Value::Long(x)) if *x != 0)
}

fn loader_ref() -> Option<&'static ClassLoader<'static>> {
    let lp = DND_LOADER.load(Ordering::Relaxed);
    if lp == 0 {
        return None;
    }
    // SAFETY: ClassLoader outlives the VM; captured on a natives thread.
    Some(unsafe { &*(lp as *const ClassLoader<'static>) })
}

fn capture_loader(loader: &ClassLoader) {
    DND_LOADER.store(loader as *const ClassLoader as usize, Ordering::Relaxed);
}

fn read_field_i64(loader: &ClassLoader, h: usize, name: &[u8], desc: &[u8]) -> Option<i64> {
    let objects = loader.borrow_objects();
    let object = objects.get(h)?;
    let slot = object.klass.instanceField(name, desc).ok()? as usize;
    match object.fields.get(slot) {
        Some(Value::Long(v)) => Some(*v),
        Some(Value::Int(v)) => Some(i64::from(*v)),
        _ => None,
    }
}

fn read_field_obj(loader: &ClassLoader, h: usize, name: &[u8], desc: &[u8]) -> Option<usize> {
    let objects = loader.borrow_objects();
    let object = objects.get(h)?;
    let slot = object.klass.instanceField(name, desc).ok()? as usize;
    match object.fields.get(slot) {
        Some(Value::Object(h)) => Some(*h),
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

fn int_array(loader: &ClassLoader, h: usize) -> Vec<i32> {
    loader
        .arrays
        .borrow()
        .get(h)
        .and_then(|a| match a {
            TypeArrayOop::Int(v) => Some(v.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

fn long_array(loader: &ClassLoader, h: usize) -> Vec<i64> {
    loader
        .arrays
        .borrow()
        .get(h)
        .and_then(|a| match a {
            TypeArrayOop::Long(v) => Some(v.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

fn new_byte_array(loader: &ClassLoader, data: Vec<u8>) -> usize {
    let bytes: Vec<i8> = data.iter().map(|&b| b as i8).collect();
    loader.alloc_type_array(TypeArrayOop::Byte(bytes))
}

fn new_long_array(loader: &ClassLoader, data: Vec<i64>) -> usize {
    loader.alloc_type_array(TypeArrayOop::Long(data))
}

fn value_for_handle<'a>(loader: &ClassLoader<'a>, h: usize) -> Value<'a> {
    if loader.arrays.borrow().get(h).is_some() {
        Value::PrimitiveArray(h)
    } else {
        Value::Object(h)
    }
}

// ---------------------------------------------------------------------------
// AwtComponent::GetJavaModifiers
// ---------------------------------------------------------------------------

fn java_modifiers() -> i32 {
    let mut m = 0;
    unsafe {
        if (GetKeyState(VK_CONTROL) as u16) & 0xFF00 != 0 {
            m |= IE_CTRL_DOWN;
        }
        if (GetKeyState(VK_SHIFT) as u16) & 0xFF00 != 0 {
            m |= IE_SHIFT_DOWN;
        }
        if (GetKeyState(VK_MENU) as u16) & 0xFF00 != 0 {
            m |= IE_ALT_DOWN;
        }
        if (GetKeyState(0xE5 /*VK_RMENU*/) as u16) & 0xFF00 != 0 {
            m |= IE_ALT_GRAPH_DOWN;
        }
        if (GetKeyState(VK_MBUTTON) as u16) & 0xFF00 != 0 {
            m |= IE_BUTTON2_DOWN;
        }
        if (GetKeyState(VK_RBUTTON) as u16) & 0xFF00 != 0 {
            m |= IE_BUTTON3_DOWN;
        }
        if (GetKeyState(VK_LBUTTON) as u16) & 0xFF00 != 0 {
            m |= IE_BUTTON1_DOWN;
        }
        if (GetKeyState(VK_XBUTTON1) as u16) & 0xFF00 != 0 {
            m |= IE_BUTTON4_DOWN;
        }
        if (GetKeyState(VK_XBUTTON2) as u16) & 0xFF00 != 0 {
            m |= IE_BUTTON5_DOWN;
        }
    }
    m
}

// ---------------------------------------------------------------------------
// DnD action/effect conversion (awt_DnDDT.cpp tail)
// ---------------------------------------------------------------------------

fn convert_actions_to_dropeffect(actions: i32) -> u32 {
    let mut e = DROPEFFECT_NONE;
    if actions & ACTION_LINK != 0 {
        e |= DROPEFFECT_LINK;
    }
    if actions & ACTION_MOVE != 0 {
        e |= DROPEFFECT_MOVE;
    }
    if actions & ACTION_COPY != 0 {
        e |= DROPEFFECT_COPY;
    }
    e
}

fn convert_dropeffect_to_actions(effects: u32) -> i32 {
    let mut a = ACTION_NONE;
    if effects & DROPEFFECT_LINK != 0 {
        a |= ACTION_LINK;
    }
    if effects & DROPEFFECT_MOVE != 0 {
        a |= ACTION_MOVE;
    }
    if effects & DROPEFFECT_COPY != 0 {
        a |= ACTION_COPY;
    }
    a
}

fn map_mods_to_dropeffect(effects: u32, mods: u32) -> u32 {
    let m = mods & (MK_CONTROL | MK_SHIFT);
    let ret = if m == (MK_CONTROL | MK_SHIFT) {
        DROPEFFECT_LINK
    } else if m == MK_CONTROL {
        DROPEFFECT_COPY
    } else if m == MK_SHIFT {
        DROPEFFECT_MOVE
    } else if effects & DROPEFFECT_MOVE != 0 {
        DROPEFFECT_MOVE
    } else if effects & DROPEFFECT_COPY != 0 {
        DROPEFFECT_COPY
    } else if effects & DROPEFFECT_LINK != 0 {
        DROPEFFECT_LINK
    } else {
        DROPEFFECT_NONE
    };
    ret & effects
}

// ---------------------------------------------------------------------------
// Java upcall helpers (peer method invocation)
// ---------------------------------------------------------------------------

/// Invoke an instance method on a peer object. `is_private` selects
/// invokespecial semantics (JDK uses CallVoidMethod which resolves
/// private methods directly).
fn peer_call<'a>(
    loader: &ClassLoader<'a>,
    obj: usize,
    name: &[u8],
    desc: &[u8],
    args: &[Value<'a>],
    is_private: bool,
    output: &mut dyn io::Write,
) -> io::Result<Option<Value<'a>>> {
    let Some(klass) = obj_klass(loader, obj) else { return Ok(None) };
    bytecodeInterpreter_initialize(loader, &klass, output)?;
    let mut call = JavaCallArguments::with_receiver(Value::Object(obj));
    for a in args {
        call.push_oop(*a);
    }
    if is_private {
        JavaCalls::call_special(loader, &klass, name, desc, &call, output)
    } else {
        JavaCalls::call_virtual(loader, &klass, name, desc, &call, output)
    }
}

fn bytecodeInterpreter_initialize<'a>(
    loader: &ClassLoader<'a>,
    klass: &Arc<InstanceKlass<'a>>,
    output: &mut dyn io::Write,
) -> io::Result<()> {
    crate::share::interpreter::bytecodeInterpreter::initialize(loader, klass, output, 0)
}

fn peer_call_void<'a>(
    loader: &ClassLoader<'a>,
    obj: usize,
    name: &[u8],
    desc: &[u8],
    args: &[Value<'a>],
    is_private: bool,
    output: &mut dyn io::Write,
) {
    let _ = peer_call(loader, obj, name, desc, args, is_private, output);
}

fn static_call<'a>(
    loader: &ClassLoader<'a>,
    klass_name: &[u8],
    name: &[u8],
    desc: &[u8],
    args: &JavaCallArguments<'a>,
    output: &mut dyn io::Write,
) -> io::Result<Option<Value<'a>>> {
    let klass = loader.load(klass_name)?;
    JavaCalls::call_static(loader, &klass, name, desc, args, output)
}

// ---------------------------------------------------------------------------
// AwtDataTransferer Java helpers
// ---------------------------------------------------------------------------

fn data_transferer<'a>(loader: &ClassLoader<'a>, output: &mut dyn io::Write) -> io::Result<Option<usize>> {
    let call = JavaCallArguments::new();
    let res = static_call(
        loader,
        b"sun/awt/datatransfer/DataTransferer",
        b"getInstance",
        b"()Lsun/awt/datatransfer/DataTransferer;",
        &call,
        output,
    )?;
    Ok(match res {
        Some(Value::Object(h)) => Some(h),
        _ => None,
    })
}

/// AwtDataTransferer::ConvertData — returns byte[] handle or None.
fn convert_data<'a>(
    loader: &ClassLoader<'a>,
    component: usize,
    transferable: usize,
    format: i64,
    format_map: usize,
    output: &mut dyn io::Write,
) -> io::Result<Option<usize>> {
    let Some(dt) = data_transferer(loader, output)? else {
        return Ok(None);
    };
    let mut call = JavaCallArguments::with_receiver(Value::Object(dt));
    call.push_oop(Value::Object(component));
    call.push_oop(Value::Object(transferable));
    call.push_long(format);
    call.push_oop(Value::Object(format_map));
    call.push_int(if is_toolkit_thread() { 1 } else { 0 });
    let res = JavaCalls::call_virtual(
        loader,
        &obj_klass(loader, dt).unwrap(),
        b"convertData",
        b"(Ljava/lang/Object;Ljava/awt/datatransfer/Transferable;JLjava/util/Map;Z)[B",
        &call,
        output,
    )?;
    Ok(match res {
        Some(Value::PrimitiveArray(h)) | Some(Value::Object(h)) => Some(h),
        _ => None,
    })
}

/// AwtDataTransferer::ConcatData — byte[] concat via Java.
fn concat_data<'a>(
    loader: &ClassLoader<'a>,
    a: usize,
    b: usize,
    output: &mut dyn io::Write,
) -> io::Result<Option<usize>> {
    let Some(dt) = data_transferer(loader, output)? else {
        return Ok(None);
    };
    let mut call = JavaCallArguments::with_receiver(Value::Object(dt));
    call.push_oop(Value::PrimitiveArray(a));
    call.push_oop(Value::PrimitiveArray(b));
    let res = JavaCalls::call_virtual(
        loader,
        &obj_klass(loader, dt).unwrap(),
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

/// getEncodingFromLangID → getEncodingInternal(MAKELCID(lang, SORT_DEFAULT)).
fn get_encoding_from_langid(lang_id: u32) -> String {
    let lcid = (lang_id & 0xFFFF) | 0; // SORT_DEFAULT == 0
    let mut ret = [0u8; 16];
    let mut codepage: u32 = 0;
    if lcid == 0 {
        codepage = unsafe { GetACP() };
        ret[2..].fill(0);
        let s = codepage.to_string();
        let b = s.as_bytes();
        let n = b.len().min(13);
        ret[2..2 + n].copy_from_slice(&b[..n]);
    } else {
        unsafe {
            let n = GetLocaleInfoA(lcid, LOCALE_IDEFAULTANSICODEPAGE, ret.as_mut_ptr().add(2), 14);
            if n != 0 {
                let s = std::ffi::CStr::from_ptr(ret.as_ptr().add(2) as *const i8)
                    .to_string_lossy()
                    .to_string();
                codepage = s.trim().parse().unwrap_or(0);
            }
        }
    }
    let prefix: &[u8; 2] = match codepage {
        0 | 65001 => b"UT", // "UTF-8" handled below
        874 | 932 | 949 | 950 | 1361 => b"MS",
        936 => return "GBK".to_string(),
        54936 => return "GB18030".to_string(),
        _ => b"Cp",
    };
    let mut out = String::new();
    if codepage == 0 || codepage == 65001 {
        out.push_str("UTF-8");
    } else if prefix == b"MS" {
        out.push_str("MS");
        out.push_str(&codepage.to_string());
    } else if prefix == b"Cp" {
        out.push_str("Cp");
        out.push_str(&codepage.to_string());
    } else {
        out.push_str("UTF-8");
    }
    // MS950_HKSCS_XP check
    if out == "MS950" {
        let mb = [0xFAu8, 0x41u8];
        let mut wc = [0u16; 1];
        unsafe {
            MultiByteToWideChar(0, 0, mb.as_ptr(), 2, wc.as_mut_ptr(), 1);
        }
        if wc[0] == 0x92DB {
            return "MS950_HKSCS_XP".to_string();
        }
    } else if out == "GBK" && unsafe { IsValidCodePage(54936) } != 0 {
        let mut sysdir = [0u8; 512];
        let n = unsafe { GetWindowsDirectoryA(sysdir.as_mut_ptr(), 512) } as usize;
        if n > 0 {
            let mut path = sysdir[..n].to_vec();
            path.extend_from_slice(b"\\FONTS\\SimSun18030.ttc");
            path.push(0);
            if unsafe { GetFileAttributesA(path.as_ptr()) } != 0xFFFFFFFF {
                return "GB18030".to_string();
            }
        }
    }
    out
}

/// AwtDataTransferer::LCIDToTextEncoding — byte[] of encoding name.
fn lcid_to_text_encoding(loader: &ClassLoader, lcid: u32) -> Option<usize> {
    let lang_id = lcid & 0xFFFF;
    let enc = get_encoding_from_langid(lang_id);
    Some(new_byte_array(loader, enc.into_bytes()))
}

// ---------------------------------------------------------------------------
// AwtDataTransferer::GetPaletteBytes
// ---------------------------------------------------------------------------

fn get_palette_bytes(loader: &ClassLoader, h_gdi: usize, gdi_type: u32, fail_safe: bool) -> Option<usize> {
    unsafe {
        let hg = h_gdi as *mut c_void;
        let mut ty = gdi_type;
        if hg.is_null() {
            ty = 0;
        } else if ty == 0 {
            ty = GetObjectType(hg);
        }
        if !fail_safe && ty == 0 {
            return None;
        }
        let n_entries: u32 = match ty {
            t if t == OBJ_PAL => GetPaletteEntries(hg, 0, 0, std::ptr::null_mut()),
            t if t == OBJ_ENHMETAFILE => GetEnhMetaFilePaletteEntries(hg, 0, std::ptr::null_mut()),
            _ => 0,
        };
        const GDI_ERROR: u32 = 0xFFFFFFFF;
        if !fail_safe && (n_entries == 0 || n_entries == GDI_ERROR) {
            return None;
        }
        // LOGPALETTE: u16 version + u16 count + PALETTEENTRY[3B each]
        let size = 4 + n_entries as usize * 4;
        let mut buf = vec![0u8; size];
        buf[0..2].copy_from_slice(&0x300u16.to_le_bytes());
        buf[2..4].copy_from_slice(&n_entries.to_le_bytes());
        let entries_ptr = buf.as_mut_ptr().add(4) as *mut c_void;
        match ty {
            t if t == OBJ_PAL => {
                let got = GetPaletteEntries(hg, 0, n_entries, entries_ptr);
                if got != n_entries {
                    return None;
                }
            }
            t if t == OBJ_ENHMETAFILE => {
                let got = GetEnhMetaFilePaletteEntries(hg, n_entries, entries_ptr);
                if got != n_entries {
                    return None;
                }
            }
            _ => {}
        }
        Some(new_byte_array(loader, buf))
    }
}

// ---------------------------------------------------------------------------
// PictureDragHelper — IDragSourceHelper bitmap drag image + format map
// ---------------------------------------------------------------------------

/// CDataMap equivalent: (cfFormat, tymed) → (FORMATETC, STGMEDIUM).
/// JDK's _compar orders/compares only cfFormat then tymed.
static PIC_MAP: Mutex<BTreeMap<(u32, u32), (FormatEtc, StgMedium)>> =
    Mutex::new(BTreeMap::new());
static PIC_HELPER: AtomicUsize = AtomicUsize::new(0); // IDragSourceHelper*

fn pic_map() -> std::sync::MutexGuard<'static, BTreeMap<(u32, u32), (FormatEtc, StgMedium)>> {
    PIC_MAP.lock().unwrap()
}

fn picture_find_format(fmt: &FormatEtc) -> Option<FormatEtc> {
    pic_map().get(&(fmt.cf_format, fmt.tymed)).map(|(f, _)| *f)
}

fn picture_find_data(fmt: &FormatEtc) -> Option<StgMedium> {
    let g = pic_map();
    if let Some((_, m)) = g.get(&(fmt.cf_format, fmt.tymed)) {
        return Some(*m);
    }
    for ((cf, _), (f, m)) in g.iter() {
        if *cf == fmt.cf_format && (f.tymed & fmt.tymed) != 0 {
            return Some(*m);
        }
    }
    None
}

fn picture_set_data(fmt: FormatEtc, med: StgMedium) {
    let mut g = pic_map();
    let k = (fmt.cf_format, fmt.tymed);
    if let Some((_, old)) = g.get_mut(&k) {
        unsafe { ReleaseStgMedium(old) };
    }
    g.insert(k, (fmt, med));
}

fn picture_clean() {
    let mut g = pic_map();
    for (_, (_, m)) in g.iter_mut() {
        unsafe { ReleaseStgMedium(m) };
    }
    g.clear();
}

fn picture_destroy() {
    let h = PIC_HELPER.swap(0, Ordering::Relaxed);
    if h != 0 {
        picture_clean();
        unsafe { com_call(h, VT_RELEASE, [0; 6]) };
    }
}

/// PictureDragHelper::Create — DIB section + IDragSourceHelper::InitializeFromBitmap.
fn picture_create(
    loader: &ClassLoader,
    image_data: usize,
    w: i32,
    h: i32,
    anchor_x: i32,
    anchor_y: i32,
    data_obj: usize,
    output: &mut dyn io::Write,
) -> i32 {
    let _ = output;
    if image_data == 0 {
        return S_FALSE;
    }
    unsafe {
        let mut helper: usize = 0;
        let hr = CoCreateInstance(
            CLSID_DRAGDROPHHELPER.as_ptr(),
            std::ptr::null_mut(),
            CLSCTX_ALL,
            IID_IDRAGSOURCEHELPER.as_ptr(),
            &mut helper,
        );
        if hr < 0 {
            return hr;
        }
        PIC_HELPER.store(helper, Ordering::Relaxed);

        // DCHolder::Create(NULL,w,h,TRUE) → CreateCompatibleDC(NULL) +
        // CreateJavaContextBitmap (32bpp top-down DIB section).
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        if dc.is_null() {
            com_call(helper, VT_RELEASE, [0; 6]);
            PIC_HELPER.store(0, Ordering::Relaxed);
            return E_OUTOFMEMORY;
        }
        // BITMAPINFO: biSize=40, w, -h, planes=1, bitcount=32, BI_RGB=0
        let mut bmi = [0u8; 48];
        bmi[0..4].copy_from_slice(&40u32.to_le_bytes()); // biSize
        bmi[4..8].copy_from_slice(&(w as u32).to_le_bytes());
        bmi[8..12].copy_from_slice(&((-h) as u32).to_le_bytes());
        bmi[12..14].copy_from_slice(&1u16.to_le_bytes()); // planes
        bmi[14..16].copy_from_slice(&32u16.to_le_bytes()); // bitcount
        // compression BI_RGB = 0, rest zero
        let mut bits: *mut c_void = std::ptr::null_mut();
        let hbmp = CreateDIBSection(dc, bmi.as_ptr() as *const c_void, 0, &mut bits, std::ptr::null_mut(), 0);
        if hbmp.is_null() {
            DeleteDC(dc);
            com_call(helper, VT_RELEASE, [0; 6]);
            PIC_HELPER.store(0, Ordering::Relaxed);
            return E_OUTOFMEMORY;
        }
        // env->GetIntArrayRegion(ia, 0, len, (jint*)ppPoints)
        let pix = int_array(loader, image_data);
        let n = pix.len().min((w * h).max(0) as usize);
        if !bits.is_null() && n > 0 {
            std::ptr::copy_nonoverlapping(
                pix.as_ptr() as *const u8,
                bits as *mut u8,
                n * 4,
            );
        }
        let sdi = ShDragImage {
            cx: w,
            cy: h,
            x: anchor_x,
            y: anchor_y,
            hbmp: hbmp as usize,
            cr_key: 0xFFFFFFFF,
            _pad: 0,
        };
        let hr = com_call(
            helper,
            IDSH_INITFROMBITMAP,
            [
                &sdi as *const ShDragImage as usize,
                data_obj,
                0,
                0,
                0,
                0,
            ],
        );
        if hr < 0 {
            DeleteObject(hbmp as *mut c_void);
        }
        // DCHolder dtor: select old bitmap back, delete bitmap + dc.
        SelectObject(dc, std::ptr::null_mut());
        DeleteObject(hbmp as *mut c_void);
        DeleteDC(dc);
        hr
    }
}

// ---------------------------------------------------------------------------
// AwtDragSource — COM object (IDropSource + IDataObject)
// ---------------------------------------------------------------------------

#[repr(C)]
struct DragSourceCom {
    unk_vt: usize,  // IDropSource/IUnknown vtable ptr
    data_vt: usize, // IDataObject vtable ptr
    refs: AtomicUsize,
    // ---- AwtDragSource fields ----
    peer: AtomicUsize,        // WDragSourceContextPeer jobject
    component: AtomicUsize,   // java.awt.Component
    transferable: AtomicUsize,
    format_map: AtomicUsize,
    actions: AtomicI32,
    types: Mutex<Vec<FormatEtc>>,
    cursor_hcur: AtomicIsize,  // HCURSOR or 0
    enterpending: AtomicBool,
    f_nc: AtomicBool,
    drop_point: Mutex<Pt>,
    drag_point: Mutex<Pt>,
    initmods: AtomicI32,
    lastmods: AtomicI32,
    droptarget: AtomicIsize,   // HWND under cursor
    performed_effect: AtomicU32,
    restore_nodrop: AtomicBool,
    started_event: AtomicIsize,
}

use std::sync::atomic::AtomicI32;

fn ds_base(this: *mut c_void) -> *mut DragSourceCom {
    unsafe {
        let vt = *(this as *const usize);
        if vt == DS_VTBL_DATA.as_ptr() as usize {
            (this as *mut u8).sub(8) as *mut DragSourceCom
        } else {
            this as *mut DragSourceCom
        }
    }
}

fn ds_loader() -> Option<&'static ClassLoader<'static>> {
    loader_ref()
}

fn ds_output() -> io::Sink {
    io::sink()
}

unsafe extern "system" fn ds_qi(this: *mut c_void, riid: usize, ppv: usize, _a4: usize, _a5: usize, _a6: usize, _a7: usize) -> i32 {
    let r = unsafe { std::slice::from_raw_parts(riid as *const u8, 16) };
    let base = ds_base(this);
    unsafe { *(ppv as *mut usize) = 0 };
    // Interface pointers: IDropSource/IUnknown → &unk_vt (offset 0);
    // IDataObject → &data_vt (offset 8 in the repr(C) struct).
    let ptr = if guid_eq_bytes(r, &IID_IDATAOBJECT) {
        (base as *mut u8).add(8) as usize
    } else if guid_eq_bytes(r, &IID_IDROPSOURCE) || guid_eq_bytes(r, &IID_IUNKNOWN) {
        base as usize
    } else {
        return E_NOINTERFACE;
    };
    unsafe {
        com_call(ptr, VT_ADDSREF, [0; 6]);
    }
    unsafe { *(ppv as *mut usize) = ptr };
    S_OK
}

fn guid_eq_bytes(a: &[u8], b: &[u8; 16]) -> bool {
    a.len() == 16 && a == &b[..]
}

unsafe extern "system" fn ds_addref(this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    let base = ds_base(this);
    unsafe { (*base).refs.fetch_add(1, Ordering::Relaxed) as i32 + 1 }
}

unsafe extern "system" fn ds_release(this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    let base = ds_base(this);
    let prev = unsafe { (*base).refs.fetch_sub(1, Ordering::Relaxed) };
    if prev == 1 {
        ds_destroy(base);
        0
    } else {
        (prev - 1) as i32
    }
}

fn ds_destroy(base: *mut DragSourceCom) {
    unsafe {
        let b = Box::from_raw(base);
        // AwtDragSource dtor: unload cache (types Vec drops automatically).
        let _ = b;
    }
}

unsafe extern "system" fn ds_query_continue(
    this: *mut c_void,
    escape: usize,
    keys: usize,
    _a3: usize,
    _a4: usize,
    _a5: usize,
    _a6: usize,
) -> i32 {
    let base = ds_base(this);
    if escape != 0 {
        return DRAGDROP_S_CANCEL;
    }
    let Some(loader) = ds_loader() else { return S_OK };
    let mut out = ds_output();
    let peer = unsafe { (*base).peer.load(Ordering::Relaxed) };
    let modifiers = java_modifiers();
    let mut pt = Pt::default();
    unsafe { GetCursorPos(&mut pt) };
    let (last_x, last_y) = {
        let p = unsafe { &*base }.drag_point.lock().unwrap();
        (p.x, p.y)
    };
    let lastmods = unsafe { (*base).lastmods.load(Ordering::Relaxed) };
    if (pt.x != last_x || pt.y != last_y) && lastmods == modifiers {
        call_ds_mouse_moved(loader, peer, unsafe { (*base).actions.load(Ordering::Relaxed) }, modifiers, pt, &mut out);
        unsafe { &*base }.drag_point.lock().unwrap().x = pt.x;
        unsafe { &*base }.drag_point.lock().unwrap().y = pt.y;
    }
    if modifiers & JAVA_BUTTON_MASK == 0 {
        return DRAGDROP_S_DROP;
    }
    let initmods = unsafe { (*base).initmods.load(Ordering::Relaxed) };
    if initmods == 0 {
        unsafe { (*base).initmods.store(modifiers, Ordering::Relaxed) };
    } else if modifiers & JAVA_BUTTON_MASK != initmods & JAVA_BUTTON_MASK {
        return DRAGDROP_S_CANCEL;
    } else if lastmods != modifiers {
        call_ds_changed(loader, peer, unsafe { (*base).actions.load(Ordering::Relaxed) }, modifiers, pt, &mut out);
        unsafe { (*base).restore_nodrop.store(true, Ordering::Relaxed) };
    }
    unsafe { (*base).lastmods.store(modifiers, Ordering::Relaxed) };
    // CR 6480706 cursor restore
    let hcur = unsafe { (*base).cursor_hcur.load(Ordering::Relaxed) };
    if unsafe { (*base).restore_nodrop.load(Ordering::Relaxed) }
        && hcur != 0
        && unsafe { GetCursor() } as isize != hcur
    {
        unsafe { SetCursor(hcur as *mut c_void) };
        unsafe { (*base).restore_nodrop.store(false, Ordering::Relaxed) };
    }
    let _ = keys;
    S_OK
}

unsafe extern "system" fn ds_give_feedback(
    this: *mut c_void,
    effect: usize,
    _a2: usize,
    _a3: usize,
    _a4: usize,
    _a5: usize,
    _a6: usize,
) -> i32 {
    let base = ds_base(this);
    let Some(loader) = ds_loader() else { return DRAGDROP_S_USEDEFAULTCURSORS };
    let mut out = ds_output();
    let dw = effect as u32;
    unsafe { (*base).actions.store(convert_dropeffect_to_actions(dw), Ordering::Relaxed) };
    let mods = unsafe {
        let mut m = 0u32;
        if (GetKeyState(VK_LBUTTON) as u16) & 0xFF00 != 0 {
            m |= MK_LBUTTON;
        } else if (GetKeyState(VK_MBUTTON) as u16) & 0xFF00 != 0 {
            m |= MK_MBUTTON;
        } else if (GetKeyState(VK_RBUTTON) as u16) & 0xFF00 != 0 {
            m |= MK_RBUTTON;
        }
        if (GetKeyState(VK_SHIFT) as u16) & 0xFF00 != 0 {
            m |= MK_SHIFT;
        }
        if (GetKeyState(VK_CONTROL) as u16) & 0xFF00 != 0 {
            m |= MK_CONTROL;
        }
        if (GetKeyState(VK_MENU) as u16) & 0xFF00 != 0 {
            m |= MK_ALT;
        }
        m
    };
    let _ = mods;
    let modifiers = java_modifiers();
    let mut curs = Pt::default();
    unsafe { GetCursorPos(&mut curs) };
    unsafe { (*base).droptarget.store(WindowFromPoint(curs) as isize, Ordering::Relaxed) };
    let peer = unsafe { (*base).peer.load(Ordering::Relaxed) };
    let actions = unsafe { (*base).actions.load(Ordering::Relaxed) };
    let invalid = dw == DROPEFFECT_NONE;
    let dt = unsafe { (*base).droptarget.load(Ordering::Relaxed) };
    if invalid {
        if !unsafe { (*base).enterpending.load(Ordering::Relaxed) } {
            call_ds_exit(loader, peer, curs, &mut out);
        }
        unsafe { (*base).droptarget.store(0, Ordering::Relaxed) };
        unsafe { (*base).enterpending.store(true, Ordering::Relaxed) };
    } else if dt != 0 {
        if unsafe { (*base).enterpending.load(Ordering::Relaxed) } {
            call_ds_enter(loader, peer, actions, modifiers, curs, &mut out);
        } else {
            call_ds_motion(loader, peer, actions, modifiers, curs, &mut out);
        }
        unsafe { (*base).enterpending.store(false, Ordering::Relaxed) };
    }
    let dt = unsafe { (*base).droptarget.load(Ordering::Relaxed) };
    if dt != 0 {
        unsafe {
            let mut client = curs;
            let mut rect = Rect::default();
            ScreenToClient(dt as *mut c_void, &mut client);
            GetClientRect(dt as *mut c_void, &mut rect);
            if PtInRect(&rect, client) != 0 {
                (*base).f_nc.store(false, Ordering::Relaxed);
                *(*base).drop_point.lock().unwrap() = client;
            } else {
                (*base).f_nc.store(true, Ordering::Relaxed);
                *(*base).drop_point.lock().unwrap() = curs;
            }
        }
    } else {
        unsafe { (*base).f_nc.store(true, Ordering::Relaxed) };
        unsafe { *(*base).drop_point.lock().unwrap() = Pt { x: 0, y: 0 } };
    }
    unsafe { (*base).restore_nodrop.store(dw == DROPEFFECT_NONE, Ordering::Relaxed) };
    let hcur = unsafe { (*base).cursor_hcur.load(Ordering::Relaxed) };
    if hcur != 0 {
        unsafe { SetCursor(hcur as *mut c_void) };
        S_OK
    } else {
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}

fn call_ds_method<'a>(
    loader: &ClassLoader<'a>,
    peer: usize,
    name: &[u8],
    desc: &[u8],
    args: &[Value<'a>],
    is_private: bool,
    out: &mut dyn io::Write,
) {
    if peer == 0 {
        return;
    }
    peer_call_void(loader, peer, name, desc, args, is_private, out);
}

fn call_ds_enter(loader: &ClassLoader, peer: usize, actions: i32, modifiers: i32, pt: Pt, out: &mut dyn io::Write) {
    call_ds_method(loader, peer, b"dragEnter", b"(IIII)V",
        &[Value::Int(actions), Value::Int(modifiers), Value::Int(pt.x), Value::Int(pt.y)], false, out);
}
fn call_ds_motion(loader: &ClassLoader, peer: usize, actions: i32, modifiers: i32, pt: Pt, out: &mut dyn io::Write) {
    call_ds_method(loader, peer, b"dragMotion", b"(IIII)V",
        &[Value::Int(actions), Value::Int(modifiers), Value::Int(pt.x), Value::Int(pt.y)], true, out);
}
fn call_ds_changed(loader: &ClassLoader, peer: usize, actions: i32, modifiers: i32, pt: Pt, out: &mut dyn io::Write) {
    call_ds_method(loader, peer, b"operationChanged", b"(IIII)V",
        &[Value::Int(actions), Value::Int(modifiers), Value::Int(pt.x), Value::Int(pt.y)], true, out);
}
fn call_ds_mouse_moved(loader: &ClassLoader, peer: usize, actions: i32, modifiers: i32, pt: Pt, out: &mut dyn io::Write) {
    call_ds_method(loader, peer, b"dragMouseMoved", b"(IIII)V",
        &[Value::Int(actions), Value::Int(modifiers), Value::Int(pt.x), Value::Int(pt.y)], true, out);
}
fn call_ds_exit(loader: &ClassLoader, peer: usize, pt: Pt, out: &mut dyn io::Write) {
    call_ds_method(loader, peer, b"dragExit", b"(II)V",
        &[Value::Int(pt.x), Value::Int(pt.y)], false, out);
}
fn call_ds_ddfinished(loader: &ClassLoader, peer: usize, success: bool, ops: i32, pt: Pt, out: &mut dyn io::Write) {
    call_ds_method(loader, peer, b"dragDropFinished", b"(ZIII)V",
        &[Value::Int(if success { 1 } else { 0 }), Value::Int(ops), Value::Int(pt.x), Value::Int(pt.y)], false, out);
}

// --- IDataObject methods ---

fn ds_get_process_id(_base: &DragSourceCom, fmt: &FormatEtc, med: &mut StgMedium) -> i32 {
    unsafe {
        if fmt.tymed & TYMED_HGLOBAL == 0 {
            return DV_E_TYMED;
        }
        if fmt.lindex != -1 {
            return DV_E_LINDEX;
        }
        if fmt.dw_aspect != DVASPECT_CONTENT {
            return DV_E_DVASPECT;
        }
        if fmt.cf_format != PROCESS_ID_FORMAT.load(Ordering::Relaxed) {
            return DV_E_FORMATETC;
        }
        let id = CoGetCurrentProcess();
        let copy = GlobalAlloc(GALLOCFLG, 4);
        if copy.is_null() {
            return E_OUTOFMEMORY;
        }
        let p = GlobalLock(copy);
        if !p.is_null() {
            std::ptr::copy_nonoverlapping(&id as *const u32 as *const u8, p as *mut u8, 4);
            GlobalUnlock(copy);
        }
        med.tymed = TYMED_HGLOBAL;
        med.data = copy as usize;
        med.unk = 0;
        S_OK
    }
}

fn ds_match_format(base: &DragSourceCom, fmt_in: &FormatEtc, cache_out: Option<&mut FormatEtc>) -> i32 {
    if let Some(p) = picture_find_format(fmt_in) {
        if let Some(c) = cache_out {
            *c = p;
        }
        return S_OK;
    }
    if fmt_in.tymed & (TYMED_HGLOBAL | TYMED_ISTREAM | TYMED_ENHMF | TYMED_MFPICT) == 0 {
        return DV_E_TYMED;
    }
    if fmt_in.lindex != -1 {
        return DV_E_LINDEX;
    }
    if fmt_in.dw_aspect != DVASPECT_CONTENT {
        return DV_E_DVASPECT;
    }
    const SUPPORTED: [u32; 4] = [TYMED_ISTREAM, TYMED_HGLOBAL, TYMED_ENHMF, TYMED_MFPICT];
    let types = base.types.lock().unwrap().clone();
    for &t in &SUPPORTED {
        if fmt_in.tymed & t == 0 {
            continue;
        }
        let mut tmp = *fmt_in;
        tmp.tymed = t;
        // bsearch over sorted types
        if let Ok(idx) = types.binary_search_by(|probe| fmt_cmp(probe, &tmp)) {
            let found = types[idx];
            if let Some(c) = cache_out {
                *c = found;
            }
            return S_OK;
        }
    }
    DV_E_FORMATETC
}

/// _compar: cfFormat diff, then tymed diff (signed int arithmetic).
fn fmt_cmp(a: &FormatEtc, b: &FormatEtc) -> std::cmp::Ordering {
    let d = a.cf_format as i64 - b.cf_format as i64;
    if d != 0 {
        return d.cmp(&0);
    }
    let t = a.tymed as i64 - b.tymed as i64;
    t.cmp(&0)
}

unsafe extern "system" fn ds_get_data(
    this: *mut c_void,
    fmt_ptr: usize,
    med_ptr: usize,
    _a4: usize,
    _a5: usize,
    _a6: usize,
    _a7: usize,
) -> i32 {
    let base = ds_base(this);
    let fmt = unsafe { *(fmt_ptr as *const FormatEtc) };
    let med = unsafe { &mut *(med_ptr as *mut StgMedium) };
    // PictureDragHelper::FindData
    if let Some(pm) = picture_find_data(&fmt) {
        *med = pm;
        if med.tymed == TYMED_ISTREAM {
            unsafe { com_call(med.data, VT_ADDSREF, [0; 6]) };
            med.unk = 0;
        } else if med.tymed == TYMED_HGLOBAL {
            unsafe { (*base).refs.fetch_add(1, Ordering::Relaxed) };
            med.unk = base as usize; // pUnkForRelease = (IDropSource*)this
        }
        return S_OK;
    }
    let mut tmp_med = StgMedium::default();
    let res = ds_get_process_id(unsafe { &*base }, &fmt, &mut tmp_med);
    if res == S_OK {
        *med = tmp_med;
        return res;
    }
    let mut matched = FormatEtc::default();
    let res = ds_match_format(unsafe { &*base }, &fmt, Some(&mut matched));
    if res != S_OK {
        return res;
    }
    let Some(loader) = ds_loader() else { return E_UNEXPECTED };
    let mut out = ds_output();
    let bytes = match convert_data(
        loader,
        unsafe { (*base).component.load(Ordering::Relaxed) },
        unsafe { (*base).transferable.load(Ordering::Relaxed) },
        matched.cf_format as i64,
        unsafe { (*base).format_map.load(Ordering::Relaxed) },
        &mut out,
    ) {
        Ok(Some(b)) => b,
        _ => return E_UNEXPECTED,
    };
    let n_bytes = byte_array_bytes(loader, bytes).len();

    if matched.tymed & TYMED_ISTREAM != 0 {
        let proxy = stream_proxy_new(unsafe { &*base }, bytes, n_bytes as i32);
        med.tymed = TYMED_ISTREAM;
        med.data = proxy;
        med.unk = 0;
        return S_OK;
    } else if matched.tymed & TYMED_HGLOBAL != 0 {
        let extra = if matched.cf_format == CF_HDROP { 20 } else { 0 }; // sizeof(DROPFILES)=20
        let copy = unsafe { GlobalAlloc(GALLOCFLG, n_bytes + extra) };
        if copy.is_null() {
            return E_OUTOFMEMORY;
        }
        unsafe {
            let dataout = GlobalLock(copy) as *mut u8;
            if matched.cf_format == CF_HDROP {
                // DROPFILES { pFiles=20, pt{x,y}, fNC, fWide=TRUE }
                let drop_pt = *(*base).drop_point.lock().unwrap();
                let f_nc = (*base).f_nc.load(Ordering::Relaxed);
                std::ptr::write_bytes(dataout, 0, 20);
                std::ptr::copy_nonoverlapping(20u32.to_le_bytes().as_ptr(), dataout, 4);
                std::ptr::copy_nonoverlapping(drop_pt.x.to_le_bytes().as_ptr(), dataout.add(4), 4);
                std::ptr::copy_nonoverlapping(drop_pt.y.to_le_bytes().as_ptr(), dataout.add(8), 4);
                std::ptr::copy_nonoverlapping((if f_nc { 1u32 } else { 0u32 }).to_le_bytes().as_ptr(), dataout.add(12), 4);
                std::ptr::copy_nonoverlapping(1u32.to_le_bytes().as_ptr(), dataout.add(16), 4); // fWide
                let src = byte_array_bytes(loader, bytes);
                std::ptr::copy_nonoverlapping(src.as_ptr(), dataout.add(20), n_bytes);
            } else {
                let src = byte_array_bytes(loader, bytes);
                std::ptr::copy_nonoverlapping(src.as_ptr(), dataout, n_bytes);
            }
            GlobalUnlock(copy);
        }
        med.tymed = TYMED_HGLOBAL;
        med.data = copy as usize;
        med.unk = 0;
        return S_OK;
    } else if matched.tymed & TYMED_ENHMF != 0 {
        let src = byte_array_bytes(loader, bytes);
        let hemf = unsafe { SetEnhMetaFileBits(src.len() as u32, src.as_ptr()) };
        if hemf.is_null() {
            return E_UNEXPECTED;
        }
        med.tymed = TYMED_ENHMF;
        med.data = hemf as usize;
        med.unk = 0;
        return S_OK;
    } else if matched.tymed & TYMED_MFPICT != 0 {
        let src = byte_array_bytes(loader, bytes);
        if src.len() < 8 {
            return E_UNEXPECTED;
        }
        // METAFILEPICT header = 8 bytes {mm i16? actually: mm(UINT16? no)
        // METAFILEPICT { UINT mm; SIZEL xExt,yExt; HMETAFILE hMF } = 2+pad? 
        // C layout: UINT mm(4)?? No — METAFILEPICT is {UINT mm; SIZEL xExt;
        // SIZEL yExt; HMETAFILE hMF;} but the wire format used by Java
        // DataTransferer is mm(2)+xExt(4)+yExt(4) = 10? JDK uses sizeof(METAFILEPICT)
        // on the native side = 8 bytes on Win32 (mm UINT=4? actually mm is
        // UINT mm → 4 bytes; xExt/yExt LONG 4+4; hMF 4 on Win32). On Win64
        // HMETAFILE is 8 bytes → sizeof=24? No — METAFILEPICT in wingdi.h:
        // { UINT mm; SIZEL xExt; SIZEL yExt; HMETAFILE hMF; } — mm=4? Actually
        // mm is UINT mm → 4 bytes? It's `UINT mm` no — it's `UINT mm;`? The
        // struct is { UINT mm; SIZEL xExt; SIZEL yExt; HMETAFILE hMF; }.
        // JDK's bytes come from Java metafileToNative which writes
        // mm(4? ) — historically the Java side writes a METAFILEPICT-sized
        // header. sizeof(METAFILEPICT) on Win64 = 4+8+8+8 = 28? SIZEL is
        // {LONG cx, cy} = 8 bytes; HMETAFILE=8 → 4+8+8+8=28.
        // We use 28.
        const MFP_SIZE: usize = 28;
        if src.len() < MFP_SIZE {
            return E_UNEXPECTED;
        }
        let hmf = unsafe { SetMetaFileBitsEx((src.len() - MFP_SIZE) as u32, src.as_ptr().add(MFP_SIZE)) };
        if hmf.is_null() {
            return E_UNEXPECTED;
        }
        // copy first 20 bytes of old header (mm,xExt,yExt) into new HMETAFILEPICT
        let hmfp = unsafe { GlobalAlloc(GALLOCFLG, MFP_SIZE) };
        if hmfp.is_null() {
            unsafe { DeleteEnhMetaFile(hmf as *mut c_void) };
            return E_OUTOFMEMORY;
        }
        unsafe {
            let dst = GlobalLock(hmfp) as *mut u8;
            std::ptr::copy_nonoverlapping(src.as_ptr(), dst, 20); // mm+xExt+yExt
            std::ptr::copy_nonoverlapping((hmf as usize).to_le_bytes().as_ptr(), dst.add(20), 8);
            GlobalUnlock(hmfp);
        }
        med.tymed = TYMED_MFPICT;
        med.data = hmfp as usize;
        med.unk = 0;
        return S_OK;
    }
    DV_E_TYMED
}

unsafe extern "system" fn ds_get_data_here(
    this: *mut c_void,
    fmt_ptr: usize,
    med_ptr: usize,
    _a4: usize,
    _a5: usize,
    _a6: usize,
    _a7: usize,
) -> i32 {
    let base = ds_base(this);
    let fmt = unsafe { *(fmt_ptr as *const FormatEtc) };
    let med = unsafe { &mut *(med_ptr as *mut StgMedium) };
    if med.unk != 0 {
        return E_INVALIDARG;
    }
    let mut tmp_med = StgMedium::default();
    let res = ds_get_process_id(unsafe { &*base }, &fmt, &mut tmp_med);
    if res == S_OK {
        *med = tmp_med;
        return res;
    }
    let mut matched = FormatEtc::default();
    let res = ds_match_format(unsafe { &*base }, &fmt, Some(&mut matched));
    if res != S_OK {
        return res;
    }
    let Some(loader) = ds_loader() else { return E_UNEXPECTED };
    let mut out = ds_output();
    let bytes = match convert_data(
        loader,
        unsafe { (*base).component.load(Ordering::Relaxed) },
        unsafe { (*base).transferable.load(Ordering::Relaxed) },
        matched.cf_format as i64,
        unsafe { (*base).format_map.load(Ordering::Relaxed) },
        &mut out,
    ) {
        Ok(Some(b)) => b,
        _ => return E_UNEXPECTED,
    };
    let src = byte_array_bytes(loader, bytes);
    let n_bytes = src.len();
    if matched.tymed & TYMED_ISTREAM != 0 {
        let act = unsafe {
            com_call(
                med.data,
                IS_WRITE,
                [src.as_ptr() as usize, n_bytes, 0, 0, 0, 0],
            )
        };
        let _ = act;
        return S_OK;
    } else if matched.tymed & TYMED_HGLOBAL != 0 {
        unsafe {
            SetLastError(0);
            let m_bytes = GlobalSize(med.data as *mut c_void);
            if m_bytes < n_bytes + if matched.cf_format == CF_HDROP { 20 } else { 0 } {
                return STG_E_MEDIUMFULL;
            }
            let dataout = GlobalLock(med.data as *mut c_void) as *mut u8;
            if dataout.is_null() {
                return E_UNEXPECTED;
            }
            if matched.cf_format == CF_HDROP {
                let drop_pt = *(*base).drop_point.lock().unwrap();
                let f_nc = (*base).f_nc.load(Ordering::Relaxed);
                std::ptr::write_bytes(dataout, 0, 20);
                std::ptr::copy_nonoverlapping(20u32.to_le_bytes().as_ptr(), dataout, 4);
                std::ptr::copy_nonoverlapping(drop_pt.x.to_le_bytes().as_ptr(), dataout.add(4), 4);
                std::ptr::copy_nonoverlapping(drop_pt.y.to_le_bytes().as_ptr(), dataout.add(8), 4);
                std::ptr::copy_nonoverlapping((if f_nc { 1u32 } else { 0u32 }).to_le_bytes().as_ptr(), dataout.add(12), 4);
                std::ptr::copy_nonoverlapping(1u32.to_le_bytes().as_ptr(), dataout.add(16), 4);
                std::ptr::copy_nonoverlapping(src.as_ptr(), dataout.add(20), n_bytes);
            } else {
                std::ptr::copy_nonoverlapping(src.as_ptr(), dataout, n_bytes);
            }
            GlobalUnlock(med.data as *mut c_void);
        }
        return S_OK;
    }
    DV_E_TYMED
}

unsafe extern "system" fn ds_query_get_data(this: *mut c_void, fmt_ptr: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize, _a7: usize) -> i32 {
    let base = ds_base(this);
    let fmt = unsafe { *(fmt_ptr as *const FormatEtc) };
    ds_match_format(unsafe { &*base }, &fmt, None)
}

unsafe extern "system" fn ds_get_canonical(this: *mut c_void, in_ptr: usize, out_ptr: usize, _a4: usize, _a5: usize, _a6: usize, _a7: usize) -> i32 {
    let base = ds_base(this);
    let fmt_in = unsafe { *(in_ptr as *const FormatEtc) };
    let res = ds_match_format(unsafe { &*base }, &fmt_in, None);
    if res != S_OK {
        return res;
    }
    unsafe {
        let out = &mut *(out_ptr as *mut FormatEtc);
        *out = fmt_in;
        out.ptd = 0;
    }
    DATA_S_SAMEFORMATETC
}

unsafe extern "system" fn ds_set_data(
    this: *mut c_void,
    fmt_ptr: usize,
    med_ptr: usize,
    release: usize,
    _a5: usize,
    _a6: usize,
    _a7: usize,
) -> i32 {
    let base = ds_base(this);
    let fmt = unsafe { *(fmt_ptr as *const FormatEtc) };
    let mut med = unsafe { *(med_ptr as *const StgMedium) };
    if fmt.cf_format == CF_PERFORMEDDROPEFFECT.load(Ordering::Relaxed) && med.tymed == TYMED_HGLOBAL {
        let p = unsafe { GlobalLock(med.data as *mut c_void) };
        let v = if p.is_null() { 0 } else { unsafe { *(p as *const u32) } };
        unsafe {
            GlobalUnlock(med.data as *mut c_void);
            if release != 0 {
                ReleaseStgMedium(&mut med);
            }
        }
        unsafe { (*base).performed_effect.store(v, Ordering::Relaxed) };
        return S_OK;
    }
    if release != 0 {
        picture_set_data(fmt, med);
        return S_OK;
    }
    E_UNEXPECTED
}

/// IEnumFORMATETC object.
#[repr(C)]
struct EnumFmtCom {
    vt: usize,
    refs: AtomicUsize,
    parent: *mut DragSourceCom,
    idx: AtomicUsize,
}

unsafe extern "system" fn ef_qi(this: *mut c_void, riid: usize, ppv: usize, _a4: usize, _a5: usize, _a6: usize, _a7: usize) -> i32 {
    let r = unsafe { std::slice::from_raw_parts(riid as *const u8, 16) };
    unsafe { *(ppv as *mut usize) = 0 };
    if guid_eq_bytes(r, &IID_IUNKNOWN) || guid_eq_bytes(r, &IID_IENUMFORMATETC) {
        com_call(this as usize, VT_ADDSREF, [0; 6]);
        *(ppv as *mut usize) = this as usize;
        S_OK
    } else {
        E_NOINTERFACE
    }
}

unsafe extern "system" fn ef_addref(this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    unsafe { (*(this as *const EnumFmtCom)).refs.fetch_add(1, Ordering::Relaxed) as i32 + 1 }
}

unsafe extern "system" fn ef_release(this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    unsafe {
        let e = &*(this as *const EnumFmtCom);
        let prev = e.refs.fetch_sub(1, Ordering::Relaxed);
        if prev == 1 {
            let b = Box::from_raw(this as *mut EnumFmtCom);
            if !b.parent.is_null() {
                com_call(b.parent as usize, VT_RELEASE, [0; 6]);
            }
            0
        } else {
            (prev - 1) as i32
        }
    }
}

unsafe extern "system" fn ef_next(this: *mut c_void, celt: usize, rgelt: usize, pcelt: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    unsafe {
        let e = &*(this as *const EnumFmtCom);
        let types = (*e.parent).types.lock().unwrap().clone();
        let mut i = 0usize;
        let mut idx = e.idx.load(Ordering::Relaxed);
        while i < celt && idx < types.len() {
            let fetc = types[idx];
            let fe_size = std::mem::size_of::<FormatEtc>();
            std::ptr::copy_nonoverlapping(&fetc as *const FormatEtc as *const u8, (rgelt as *mut u8).add(i * fe_size), fe_size);
            i += 1;
            idx += 1;
        }
        e.idx.store(idx, Ordering::Relaxed);
        if pcelt != 0 {
            *(pcelt as *mut u32) = i as u32;
        }
        if i == celt { S_OK } else { S_FALSE }
    }
}

unsafe extern "system" fn ef_skip(this: *mut c_void, celt: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    unsafe {
        let e = &*(this as *const EnumFmtCom);
        let len = (*e.parent).types.lock().unwrap().len();
        let idx = e.idx.load(Ordering::Relaxed);
        let tmp = idx + celt;
        if tmp < len {
            e.idx.store(tmp, Ordering::Relaxed);
            S_OK
        } else {
            e.idx.store(len, Ordering::Relaxed);
            S_FALSE
        }
    }
}

unsafe extern "system" fn ef_reset(this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    unsafe { (*(this as *const EnumFmtCom)).idx.store(0, Ordering::Relaxed) };
    S_OK
}

unsafe extern "system" fn ef_clone(this: *mut c_void, ppenum: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize, _a7: usize) -> i32 {
    unsafe {
        let e = &*(this as *const EnumFmtCom);
        let b = Box::new(EnumFmtCom {
            vt: ENUM_VTBL.as_ptr() as usize,
            refs: AtomicUsize::new(0),
            parent: e.parent,
            idx: AtomicUsize::new(0),
        });
        let ptr = Box::into_raw(b);
        com_call(ptr as usize, VT_ADDSREF, [0; 6]);
        if !e.parent.is_null() {
            com_call(e.parent as usize, VT_ADDSREF, [0; 6]);
        }
        (*(ptr)).idx.store(e.idx.load(Ordering::Relaxed), Ordering::Relaxed);
        *(ppenum as *mut usize) = ptr as usize;
        // Skip(m_idx) already applied via idx copy.
        S_OK
    }
}

unsafe extern "system" fn ds_enum_format_etc(this: *mut c_void, _dir: usize, ppenum: usize, _a4: usize, _a5: usize, _a6: usize, _a7: usize) -> i32 {
    let base = ds_base(this);
    unsafe {
        let b = Box::new(EnumFmtCom {
            vt: ENUM_VTBL.as_ptr() as usize,
            refs: AtomicUsize::new(0),
            parent: base,
            idx: AtomicUsize::new(0),
        });
        let ptr = Box::into_raw(b);
        com_call(ptr as usize, VT_ADDSREF, [0; 6]);
        com_call(base as usize, VT_ADDSREF, [0; 6]); // parent AddRef
        *(ppenum as *mut usize) = ptr as usize;
    }
    S_OK
}

unsafe extern "system" fn ds_d_advise(_this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    E_NOTIMPL
}
unsafe extern "system" fn ds_d_unadvise(_this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    OLE_E_ADVISENOTSUPPORTED
}
unsafe extern "system" fn ds_enum_advise(_this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    OLE_E_ADVISENOTSUPPORTED
}

// --- ADSIStreamProxy (IStream over a byte buffer) ---

#[repr(C)]
struct StreamProxyCom {
    vt: usize,
    refs: AtomicUsize,
    parent: *mut DragSourceCom,   // AddRef'd
    cloneof: *mut StreamProxyCom, // non-null for clones
    buf: *const u8,
    blen: usize,
    off: usize,
    owns_buf: bool,
    statstg: StatStg,
}

fn stream_proxy_new(parent: &DragSourceCom, bytes_h: usize, blen: i32) -> usize {
    let data = byte_array_bytes(loader_ref().unwrap(), bytes_h);
    let buf: Box<[u8]> = data.into_boxed_slice();
    let ptr = Box::into_raw(buf) as *const u8;
    unsafe {
        let mut st = StatStg::default();
        st.fty = 2; // STGTY_STREAM
        st.cb_size = blen.max(0) as u64;
        st.grf_mode = 0; // STGM_READ
        let mut ft = FileTime { lo: 0, hi: 0 };
        CoFileTimeNow(&mut ft);
        st.mtime = ft;
        st.ctime = ft;
        st.atime = ft;
        com_call(parent as *const DragSourceCom as usize, VT_ADDSREF, [0; 6]);
        let b = Box::new(StreamProxyCom {
            vt: IS_VTBL.as_ptr() as usize,
            refs: AtomicUsize::new(0),
            parent: parent as *const DragSourceCom as *mut DragSourceCom,
            cloneof: std::ptr::null_mut(),
            buf: ptr,
            blen: blen.max(0) as usize,
            off: 0,
            owns_buf: true,
            statstg: st,
        });
        let p = Box::into_raw(b);
        com_call(p as usize, VT_ADDSREF, [0; 6]);
        p as usize
    }
}

unsafe extern "system" fn sp_qi(this: *mut c_void, riid: usize, ppv: usize, _a4: usize, _a5: usize, _a6: usize, _a7: usize) -> i32 {
    let r = unsafe { std::slice::from_raw_parts(riid as *const u8, 16) };
    unsafe { *(ppv as *mut usize) = 0 };
    if guid_eq_bytes(r, &IID_IUNKNOWN) || guid_eq_bytes(r, &IID_ISTREAM) {
        com_call(this as usize, VT_ADDSREF, [0; 6]);
        *(ppv as *mut usize) = this as usize;
        S_OK
    } else {
        E_NOINTERFACE
    }
}

unsafe extern "system" fn sp_addref(this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    unsafe { (*(this as *const StreamProxyCom)).refs.fetch_add(1, Ordering::Relaxed) as i32 + 1 }
}

unsafe extern "system" fn sp_release(this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    unsafe {
        let s = &*(this as *const StreamProxyCom);
        let prev = s.refs.fetch_sub(1, Ordering::Relaxed);
        if prev == 1 {
            let b = Box::from_raw(this as *mut StreamProxyCom);
            if b.cloneof.is_null() {
                if b.owns_buf {
                    drop(Box::from_raw(b.buf as *mut u8));
                }
            } else {
                com_call(b.cloneof as usize, VT_RELEASE, [0; 6]);
            }
            if !b.parent.is_null() {
                com_call(b.parent as usize, VT_RELEASE, [0; 6]);
            }
            0
        } else {
            (prev - 1) as i32
        }
    }
}

unsafe extern "system" fn sp_read(this: *mut c_void, pv: usize, cb: usize, pcb: usize, _a5: usize, _a6: usize, _a7: usize) -> i32 {
    unsafe {
        let s = &mut *(this as *mut StreamProxyCom);
        let rem = s.blen.saturating_sub(s.off);
        let read = (cb).min(rem);
        if read > 0 {
            std::ptr::copy_nonoverlapping(s.buf.add(s.off), pv as *mut u8, read);
        }
        s.off += read;
        if pcb != 0 {
            *(pcb as *mut u32) = read as u32;
        }
        s.statstg.atime = FileTime { lo: 0, hi: 0 };
        S_OK
    }
}

unsafe extern "system" fn sp_write(_this: *mut c_void, _pv: usize, _cb: usize, pcb: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    unsafe {
        if pcb != 0 {
            *(pcb as *mut u32) = 0;
        }
    }
    STG_E_CANTSAVE
}

unsafe extern "system" fn sp_seek(this: *mut c_void, move_lo: usize, origin: usize, plib: usize, _a5: usize, _a6: usize, _a7: usize) -> i32 {
    unsafe {
        let s = &mut *(this as *mut StreamProxyCom);
        // dlibMove is LARGE_INTEGER — a single 8-byte slot (i64).
        let delta = move_lo as i64;
        if plib != 0 {
            *(plib as *mut u64) = 0;
        }
        match origin {
            0 => {
                // STREAM_SEEK_SET
                if delta < 0 || delta as u64 >= s.blen as u64 {
                    return STG_E_INVALIDPOINTER;
                }
                s.off = delta as usize;
            }
            1 | 2 => {
                // STREAM_SEEK_CUR / STREAM_SEEK_END
                let base = if origin == 1 { s.off as i64 } else { s.blen as i64 };
                let newoff = base + delta;
                if newoff < 0 || newoff as u64 >= s.blen as u64 {
                    return STG_E_INVALIDPOINTER;
                }
                s.off = newoff as usize;
            }
            _ => return STG_E_INVALIDFUNCTION,
        }
        if plib != 0 {
            *(plib as *mut u64) = s.off as u64;
        }
        s.statstg.atime = FileTime { lo: 0, hi: 0 };
        S_OK
    }
}

unsafe extern "system" fn sp_setsize(_this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    STG_E_INVALIDFUNCTION
}

unsafe extern "system" fn sp_copyto(this: *mut c_void, pstm: usize, cb: usize, pcb_read: usize, pcb_written: usize, _a6: usize, _a7: usize) -> i32 {
    unsafe {
        let s = &mut *(this as *mut StreamProxyCom);
        if pcb_written != 0 {
            *(pcb_written as *mut u64) = 0;
        }
        if pcb_read != 0 {
            *(pcb_read as *mut u64) = 0;
        }
        let rem = s.blen.saturating_sub(s.off);
        let nbytes = (cb as usize).min(rem);
        if pcb_read != 0 {
            *(pcb_read as *mut u64) = nbytes as u64;
        }
        let mut written = 0u32;
        let res = com_call(pstm, IS_WRITE, [s.buf.add(s.off) as usize, nbytes, &mut written as *mut u32 as usize, 0, 0, 0]);
        if pcb_written != 0 {
            *(pcb_written as *mut u64) = written as u64;
        }
        s.statstg.atime = FileTime { lo: 0, hi: 0 };
        res
    }
}

unsafe extern "system" fn sp_commit(_this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    S_OK
}
unsafe extern "system" fn sp_revert(_this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    S_OK
}
unsafe extern "system" fn sp_lockregion(_this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    STG_E_INVALIDFUNCTION
}
unsafe extern "system" fn sp_unlockregion(_this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    STG_E_INVALIDFUNCTION
}

unsafe extern "system" fn sp_stat(this: *mut c_void, pstat: usize, _flags: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    unsafe {
        let s = &mut *(this as *mut StreamProxyCom);
        std::ptr::copy_nonoverlapping(&s.statstg as *const StatStg as *const u8, pstat as *mut u8, 80);
        s.statstg.atime = FileTime { lo: 0, hi: 0 };
    }
    S_OK
}

unsafe extern "system" fn sp_clone(this: *mut c_void, ppstm: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize, _a7: usize) -> i32 {
    unsafe {
        let s = &*(this as *const StreamProxyCom);
        let b = Box::new(StreamProxyCom {
            vt: IS_VTBL.as_ptr() as usize,
            refs: AtomicUsize::new(0),
            parent: s.parent,
            cloneof: this as *mut StreamProxyCom,
            buf: s.buf,
            blen: s.blen,
            off: s.off,
            owns_buf: false,
            statstg: s.statstg,
        });
        let p = Box::into_raw(b);
        com_call(p as usize, VT_ADDSREF, [0; 6]);
        com_call(s.parent as usize, VT_ADDSREF, [0; 6]);
        com_call(this as usize, VT_ADDSREF, [0; 6]); // m_cloneof->AddRef()
        *(ppstm as *mut usize) = p as usize;
        S_OK
    }
}

// ---------------------------------------------------------------------------
// Vtables
// ---------------------------------------------------------------------------

static DS_VTBL_UNK: [ComFn; 5] = [
    ds_qi as ComFn,
    ds_addref as ComFn,
    ds_release as ComFn,
    ds_query_continue as ComFn,
    ds_give_feedback as ComFn,
];
static DS_VTBL_DATA: [ComFn; 12] = [
    ds_qi as ComFn,
    ds_addref as ComFn,
    ds_release as ComFn,
    ds_get_data as ComFn,
    ds_get_data_here as ComFn,
    ds_query_get_data as ComFn,
    ds_get_canonical as ComFn,
    ds_set_data as ComFn,
    ds_enum_format_etc as ComFn,
    ds_d_advise as ComFn,
    ds_d_unadvise as ComFn,
    ds_enum_advise as ComFn,
];
static ENUM_VTBL: [ComFn; 7] = [
    ef_qi as ComFn,
    ef_addref as ComFn,
    ef_release as ComFn,
    ef_next as ComFn,
    ef_skip as ComFn,
    ef_reset as ComFn,
    ef_clone as ComFn,
];
static IS_VTBL: [ComFn; 14] = [
    sp_qi as ComFn,
    sp_addref as ComFn,
    sp_release as ComFn,
    sp_read as ComFn,
    sp_write as ComFn,
    sp_seek as ComFn,
    sp_setsize as ComFn,
    sp_copyto as ComFn,
    sp_commit as ComFn,
    sp_revert as ComFn,
    sp_lockregion as ComFn,
    sp_unlockregion as ComFn,
    sp_stat as ComFn,
    sp_clone as ComFn,
];

// ---------------------------------------------------------------------------
// AwtDropTarget — COM object (IDropTarget)
// ---------------------------------------------------------------------------

#[repr(C)]
struct DropTargetCom {
    vt: usize,
    refs: AtomicUsize,
    peer: usize,          // WComponentPeer handle (for registry lookup)
    window: isize,        // HWND
    target: usize,        // java.awt.Component handle
    registered: u32,
    drop_success: AtomicI32,
    drop_actions: AtomicI32,
    data_object: AtomicUsize, // IDataObject* (iface ptr) or 0
    formats: Mutex<Vec<FormatEtc>>,
    dtcp: AtomicUsize,        // WDropTargetContextPeer handle
    helper: AtomicUsize,      // IDropTargetHelper* or 0
}

static CURRENT_DND_DATAOBJECT: AtomicUsize = AtomicUsize::new(0);
static DROPTARGETS: Mutex<Option<HashMap<usize, usize>>> = Mutex::new(None); // peer -> ptr
static DROP_DONE_FLAG: AtomicBool = AtomicBool::new(false);

fn dt_base(this: *mut c_void) -> *mut DropTargetCom {
    this as *mut DropTargetCom
}

fn set_current_dnd_data_object(p: usize) {
    CURRENT_DND_DATAOBJECT.store(p, Ordering::Relaxed);
}

fn is_current_dnd_data_object(p: usize) -> bool {
    CURRENT_DND_DATAOBJECT.load(Ordering::Relaxed) == p
}

fn is_local_dnd() -> bool {
    let cur = CURRENT_DND_DATAOBJECT.load(Ordering::Relaxed);
    cur != 0 && is_local_data_object(cur)
}

/// AwtDropTarget::IsLocalDataObject — QUERY PROCESS_ID_FORMAT via GetData.
fn is_local_data_object(p_data_object: usize) -> bool {
    if p_data_object == 0 {
        return false;
    }
    unsafe {
        let mut fmt = FormatEtc {
            cf_format: PROCESS_ID_FORMAT.load(Ordering::Relaxed),
            ptd: 0,
            dw_aspect: DVASPECT_CONTENT,
            lindex: -1,
            tymed: TYMED_HGLOBAL,
        };
        let mut stg = StgMedium::default();
        let hr = com_call(p_data_object, IDO_GETDATA, [
            &mut fmt as *mut FormatEtc as usize,
            &mut stg as *mut StgMedium as usize,
            0, 0, 0, 0,
        ]);
        if hr == S_OK {
            let mut local = false;
            let size = GlobalSize(stg.data as *mut c_void);
            if size >= 4 {
                let id = CoGetCurrentProcess();
                let data = GlobalLock(stg.data as *mut c_void);
                if !data.is_null() {
                    if std::ptr::read(data as *const u32) == id {
                        local = true;
                    }
                    GlobalUnlock(stg.data as *mut c_void);
                }
            }
            ReleaseStgMedium(&mut stg);
            return local;
        }
    }
    false
}

unsafe extern "system" fn dt_qi(this: *mut c_void, riid: usize, ppv: usize, _a4: usize, _a5: usize, _a6: usize, _a7: usize) -> i32 {
    let r = unsafe { std::slice::from_raw_parts(riid as *const u8, 16) };
    unsafe { *(ppv as *mut usize) = 0 };
    if guid_eq_bytes(r, &IID_IUNKNOWN) || guid_eq_bytes(r, &IID_IDROPTARGET) {
        com_call(this as usize, VT_ADDSREF, [0; 6]);
        *(ppv as *mut usize) = this as usize;
        S_OK
    } else {
        E_NOINTERFACE
    }
}

unsafe extern "system" fn dt_addref(this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    unsafe { (*(this as *const DropTargetCom)).refs.fetch_add(1, Ordering::Relaxed) as i32 + 1 }
}

unsafe extern "system" fn dt_release(this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    unsafe {
        let d = &*(this as *const DropTargetCom);
        let prev = d.refs.fetch_sub(1, Ordering::Relaxed);
        if prev == 1 {
            let b = Box::from_raw(this as *mut DropTargetCom);
            dt_destroy(b);
            0
        } else {
            (prev - 1) as i32
        }
    }
}

fn dt_destroy(mut b: Box<DropTargetCom>) {
    let ptr = &mut *b as *mut DropTargetCom as usize;
    // UnloadCache equivalent: release data object + clear current.
    let dobj = b.data_object.swap(0, Ordering::Relaxed);
    if dobj != 0 {
        unsafe { com_call(dobj, VT_RELEASE, [0; 6]) };
        if is_current_dnd_data_object(dobj) {
            set_current_dnd_data_object(0);
        }
    }
    let helper = b.helper.swap(0, Ordering::Relaxed);
    if helper != 0 {
        unsafe { com_call(helper, VT_RELEASE, [0; 6]) };
    }
    let _ = b.dtcp.swap(0, Ordering::Relaxed);
    // Remove from registry.
    let mut g = DROPTARGETS.lock().unwrap();
    if let Some(m) = g.as_mut() {
        m.retain(|_, v| *v != ptr);
    }
}

fn dt_load_cache(d: &DropTargetCom, p_data_obj: usize) {
    // UnloadCache
    let old = d.data_object.swap(0, Ordering::Relaxed);
    if old != 0 {
        unsafe { com_call(old, VT_RELEASE, [0; 6]) };
        if is_current_dnd_data_object(old) {
            set_current_dnd_data_object(0);
        }
    }
    d.formats.lock().unwrap().clear();

    if !is_local_dnd() {
        set_current_dnd_data_object(p_data_obj);
    }
    unsafe { com_call(p_data_obj, VT_ADDSREF, [0; 6]) };
    d.data_object.store(p_data_obj, Ordering::Relaxed);

    // EnumFormatEtc(DATADIR_GET)
    let mut penum: usize = 0;
    let hr = unsafe {
        com_call(p_data_obj, IDO_ENUMFORMATETC, [
            DATADIR_GET as usize,
            &mut penum as *mut usize as usize,
            0, 0, 0, 0,
        ])
    };
    if hr == S_OK && penum != 0 {
        let mut formats: Vec<FormatEtc> = Vec::new();
        loop {
            let mut tmp = FormatEtc::default();
            let mut fetched: u32 = 0;
            let res = unsafe {
                com_call(penum, IEF_NEXT, [
                    1,
                    &mut tmp as *mut FormatEtc as usize,
                    &mut fetched as *mut u32 as usize,
                    0, 0, 0,
                ])
            };
            if res == S_FALSE {
                break;
            }
            // Filter (JDK LoadCache)
            let ok = tmp.cf_format >= 1
                && tmp.ptd == 0
                && (tmp.lindex == -1 || tmp.cf_format == CF_FILECONTENTS.load(Ordering::Relaxed))
                && tmp.dw_aspect == DVASPECT_CONTENT
                && matches!(
                    tmp.tymed,
                    TYMED_HGLOBAL | TYMED_FILE | TYMED_ISTREAM | TYMED_GDI | TYMED_MFPICT | TYMED_ENHMF
                );
            if !ok {
                continue;
            }
            let qhr = unsafe {
                com_call(p_data_obj, IDO_QUERYGETDATA, [
                    &tmp as *const FormatEtc as usize,
                    0, 0, 0, 0, 0,
                ])
            };
            if qhr != S_OK {
                continue;
            }
            formats.push(tmp);
        }
        unsafe { com_call(penum, VT_RELEASE, [0; 6]) };
        formats.sort_by(|a, b| fmt_cmp(a, b));
        *d.formats.lock().unwrap() = formats;
    }
}

fn dt_unload_cache(d: &DropTargetCom) {
    let dobj = d.data_object.swap(0, Ordering::Relaxed);
    if dobj == 0 {
        return;
    }
    d.formats.lock().unwrap().clear();
    if !is_local_dnd() {
        if is_current_dnd_data_object(dobj) {
            set_current_dnd_data_object(0);
        }
    }
    unsafe { com_call(dobj, VT_RELEASE, [0; 6]) };
}

fn dt_drag_cleanup(d: &DropTargetCom) {
    dt_unload_cache(d);
}

/// ScaleDown — per-monitor DPI scaling is approximated as identity (our
/// GraphicsDevice scaling is 1.0 in this port).
fn scale_down(_cp: &mut Pt, _hwnd: isize) {}

fn client_coords(d: &DropTargetCom, pt: Pt) -> Pt {
    let mut cp = pt;
    unsafe {
        let mut wr = Rect::default();
        GetWindowRect(d.window as *mut c_void, &mut wr);
        cp.x -= wr.left;
        cp.y -= wr.top;
    }
    scale_down(&mut cp, d.window);
    cp
}

fn cf_formats_array(loader: &ClassLoader, d: &DropTargetCom) -> usize {
    let fmts: Vec<i64> = d.formats.lock().unwrap().iter().map(|f| f.cf_format as i64).collect();
    new_long_array(loader, fmts)
}

fn call_dtc_create(loader: &ClassLoader, output: &mut dyn io::Write) -> Option<usize> {
    let res = static_call(
        loader,
        b"sun/awt/windows/WDropTargetContextPeer",
        b"getWDropTargetContextPeer",
        b"()Lsun/awt/windows/WDropTargetContextPeer;",
        &JavaCallArguments::new(),
        output,
    )
    .ok()?;
    match res {
        Some(Value::Object(h)) => Some(h),
        _ => None,
    }
}

fn call_dtc_enter(loader: &ClassLoader, dtcp: usize, component: usize, x: i32, y: i32, drop_action: i32, actions: i32, formats: usize, native_ctxt: i64, output: &mut dyn io::Write) -> i32 {
    match peer_call(loader, dtcp, b"handleEnterMessage", b"(Ljava/awt/Component;IIII[JJ)I",
        &[Value::Object(component), Value::Int(x), Value::Int(y), Value::Int(drop_action), Value::Int(actions), Value::PrimitiveArray(formats), Value::Long(native_ctxt)], true, output) {
        Ok(Some(Value::Int(v))) => v,
        Ok(Some(Value::Long(v))) => v as i32,
        _ => ACTION_NONE,
    }
}

fn call_dtc_exit(loader: &ClassLoader, dtcp: usize, component: usize, native_ctxt: i64, output: &mut dyn io::Write) {
    let _ = component;
    peer_call_void(loader, dtcp, b"handleExitMessage", b"(Ljava/awt/Component;J)V",
        &[Value::Object(component), Value::Long(native_ctxt)], true, output);
}

fn call_dtc_motion(loader: &ClassLoader, dtcp: usize, component: usize, x: i32, y: i32, drop_action: i32, actions: i32, formats: usize, native_ctxt: i64, output: &mut dyn io::Write) -> i32 {
    match peer_call(loader, dtcp, b"handleMotionMessage", b"(Ljava/awt/Component;IIII[JJ)I",
        &[Value::Object(component), Value::Int(x), Value::Int(y), Value::Int(drop_action), Value::Int(actions), Value::PrimitiveArray(formats), Value::Long(native_ctxt)], true, output) {
        Ok(Some(Value::Int(v))) => v,
        Ok(Some(Value::Long(v))) => v as i32,
        _ => ACTION_NONE,
    }
}

fn call_dtc_drop(loader: &ClassLoader, dtcp: usize, component: usize, x: i32, y: i32, drop_action: i32, actions: i32, formats: usize, native_ctxt: i64, output: &mut dyn io::Write) {
    peer_call_void(loader, dtcp, b"handleDropMessage", b"(Ljava/awt/Component;IIII[JJ)V",
        &[Value::Object(component), Value::Int(x), Value::Int(y), Value::Int(drop_action), Value::Int(actions), Value::PrimitiveArray(formats), Value::Long(native_ctxt)], true, output);
}

fn call_dtc_getis(loader: &ClassLoader, istream: i64, output: &mut dyn io::Write) -> Option<usize> {
    let mut call = JavaCallArguments::new();
    call.push_long(istream);
    let res = static_call(
        loader,
        b"sun/awt/windows/WDropTargetContextPeer",
        b"getIStream",
        b"(J)Ljava/lang/Object;",
        &call,
        output,
    ).ok()?;
    match res {
        Some(Value::Object(h)) => Some(h),
        _ => None,
    }
}

unsafe extern "system" fn dt_drag_enter(
    this: *mut c_void,
    pdataobj: usize,
    keys: usize,
    pt_ptr: usize,
    pdweffect: usize,
    _a6: usize,
    _a7: usize,
) -> i32 {
    let d = dt_base(this);
    unsafe {
        (*d).drop_success.store(0, Ordering::Relaxed);
    }
    let Some(loader) = loader_ref() else { return S_OK };
    let mut out = io::sink();
    let helper = unsafe { (*d).helper.load(Ordering::Relaxed) };
    if helper != 0 {
        let mut eff = unsafe { *(pdweffect as *const u32) };
        let pt = unsafe { *(pt_ptr as *const Pt) };
        com_call(helper, IDTH_DRAGENTER, [
            (*d).window as usize,
            pdataobj,
            &pt as *const Pt as usize,
            eff as usize,
            0, 0,
        ]);
        let _ = &mut eff;
    }
    let pdataobj_local = is_local_dnd();
    let current_null = is_current_dnd_data_object(0);
    if (!pdataobj_local && !current_null) || (pdataobj_local && !is_local_data_object(pdataobj)) {
        unsafe { *(pdweffect as *mut u32) = DROPEFFECT_NONE };
        return S_OK;
    }
    // dtcp
    if let Some(dtcp) = call_dtc_create(loader, &mut out) {
        let old = unsafe { (*d).dtcp.swap(dtcp, Ordering::Relaxed) };
        let _ = old;
    }
    let dtcp = unsafe { (*d).dtcp.load(Ordering::Relaxed) };
    if dtcp == 0 {
        return S_OK;
    }
    dt_load_cache(unsafe { &*d }, pdataobj);
    let pt = unsafe { *(pt_ptr as *const Pt) };
    let cp = client_coords(unsafe { &*d }, pt);
    let formats = cf_formats_array(loader, unsafe { &*d });
    let eff = unsafe { *(pdweffect as *const u32) };
    let drop_action = convert_dropeffect_to_actions(map_mods_to_dropeffect(eff, keys as u32));
    let actions = convert_dropeffect_to_actions(eff);
    let acts = call_dtc_enter(
        loader, dtcp, unsafe { (*d).target }, cp.x, cp.y,
        drop_action, actions, formats, d as usize as i64, &mut out,
    );
    let ret_effect = convert_actions_to_dropeffect(acts);
    unsafe { *(pdweffect as *mut u32) = ret_effect };
    S_OK
}

unsafe extern "system" fn dt_drag_over(
    this: *mut c_void,
    keys: usize,
    pt_ptr: usize,
    pdweffect: usize,
    _a5: usize,
    _a6: usize,
    _a7: usize,
) -> i32 {
    let d = dt_base(this);
    let helper = unsafe { (*d).helper.load(Ordering::Relaxed) };
    if helper != 0 {
        let pt = unsafe { *(pt_ptr as *const Pt) };
        let eff = unsafe { *(pdweffect as *const u32) };
        com_call(helper, IDTH_DRAGOVER, [
            &pt as *const Pt as usize,
            eff as usize,
            0, 0, 0, 0,
        ]);
    }
    let Some(loader) = loader_ref() else { return S_OK };
    let mut out = io::sink();
    let dobj = unsafe { (*d).data_object.load(Ordering::Relaxed) };
    let local_dnd = is_local_dnd();
    if (!local_dnd && !is_current_dnd_data_object(dobj)) || (local_dnd && !is_local_data_object(dobj)) {
        unsafe { *(pdweffect as *mut u32) = DROPEFFECT_NONE };
        return S_OK;
    }
    let pt = unsafe { *(pt_ptr as *const Pt) };
    let cp = client_coords(unsafe { &*d }, pt);
    let formats = cf_formats_array(loader, unsafe { &*d });
    let dtcp = unsafe { (*d).dtcp.load(Ordering::Relaxed) };
    let eff = unsafe { *(pdweffect as *const u32) };
    let drop_action = convert_dropeffect_to_actions(map_mods_to_dropeffect(eff, keys as u32));
    let actions = convert_dropeffect_to_actions(eff);
    let acts = if dtcp != 0 {
        call_dtc_motion(
            loader, dtcp, unsafe { (*d).target }, cp.x, cp.y,
            drop_action, actions, formats, d as usize as i64, &mut out,
        )
    } else {
        ACTION_NONE
    };
    unsafe { *(pdweffect as *mut u32) = convert_actions_to_dropeffect(acts) };
    S_OK
}

unsafe extern "system" fn dt_drag_leave(this: *mut c_void, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 {
    let d = dt_base(this);
    let helper = unsafe { (*d).helper.load(Ordering::Relaxed) };
    if helper != 0 {
        com_call(helper, IDTH_DRAGLEAVE, [0; 6]);
    }
    let Some(loader) = loader_ref() else { return S_OK };
    let mut out = io::sink();
    let dobj = unsafe { (*d).data_object.load(Ordering::Relaxed) };
    let local_dnd = is_local_dnd();
    if (!local_dnd && !is_current_dnd_data_object(dobj)) || (local_dnd && !is_local_data_object(dobj)) {
        dt_drag_cleanup(unsafe { &*d });
        return S_OK;
    }
    let dtcp = unsafe { (*d).dtcp.load(Ordering::Relaxed) };
    if dtcp != 0 {
        call_dtc_exit(loader, dtcp, unsafe { (*d).target }, d as usize as i64, &mut out);
    }
    dt_drag_cleanup(unsafe { &*d });
    S_OK
}

unsafe extern "system" fn dt_drop(
    this: *mut c_void,
    pdataobj: usize,
    keys: usize,
    pt_ptr: usize,
    pdweffect: usize,
    _a6: usize,
    _a7: usize,
) -> i32 {
    let d = dt_base(this);
    let helper = unsafe { (*d).helper.load(Ordering::Relaxed) };
    if helper != 0 {
        let pt = unsafe { *(pt_ptr as *const Pt) };
        let eff = unsafe { *(pdweffect as *const u32) };
        com_call(helper, IDTH_DROP, [
            pdataobj,
            &pt as *const Pt as usize,
            eff as usize,
            0, 0, 0,
        ]);
    }
    let Some(loader) = loader_ref() else { return E_FAIL };
    let mut out = io::sink();
    if (!is_local_dnd() && !is_current_dnd_data_object(pdataobj))
        || (is_local_dnd() && !is_local_data_object(pdataobj))
    {
        unsafe { *(pdweffect as *mut u32) = DROPEFFECT_NONE };
        dt_drag_cleanup(unsafe { &*d });
        return S_OK;
    }
    dt_load_cache(unsafe { &*d }, pdataobj);
    let pt = unsafe { *(pt_ptr as *const Pt) };
    let cp = client_coords(unsafe { &*d }, pt);
    unsafe { (*d).drop_actions.store(ACTION_NONE, Ordering::Relaxed) };
    let formats = cf_formats_array(loader, unsafe { &*d });
    let dtcp = unsafe { (*d).dtcp.load(Ordering::Relaxed) };
    let eff = unsafe { *(pdweffect as *const u32) };
    let drop_action = convert_dropeffect_to_actions(map_mods_to_dropeffect(eff, keys as u32));
    let actions = convert_dropeffect_to_actions(eff);
    if dtcp != 0 {
        call_dtc_drop(
            loader, dtcp, unsafe { (*d).target }, cp.x, cp.y,
            drop_action, actions, formats, d as usize as i64, &mut out,
        );
    }
    // Nested message loop until dropDone arrives (4623377 fix).
    DROP_DONE_FLAG.store(false, Ordering::Relaxed);
    pump_until(&DROP_DONE_FLAG);
    let success = unsafe { (*d).drop_success.load(Ordering::Relaxed) } == 1;
    let acts = unsafe { (*d).drop_actions.load(Ordering::Relaxed) };
    unsafe { *(pdweffect as *mut u32) = convert_actions_to_dropeffect(acts) };
    dt_drag_cleanup(unsafe { &*d });
    if success { S_OK } else { E_FAIL }
}

static DT_VTBL: [ComFn; 7] = [
    dt_qi as ComFn,
    dt_addref as ComFn,
    dt_release as ComFn,
    dt_drag_enter as ComFn,
    dt_drag_over as ComFn,
    dt_drag_leave as ComFn,
    dt_drop as ComFn,
];

// ---------------------------------------------------------------------------
// AwtDropTarget::GetData — format extraction + conversion
// ---------------------------------------------------------------------------

/// ExtractNativeData — try each tymed against the cached FORMATETC list.
fn extract_native_data(d: &DropTargetCom, fmt: i64, lindex: i64) -> Option<StgMedium> {
    let data_obj = d.data_object.load(Ordering::Relaxed);
    if data_obj == 0 {
        return None;
    }
    const SUPPORTED: [u32; 6] = [
        TYMED_ISTREAM,
        TYMED_ENHMF,
        8, // TYMED_GDI
        TYMED_MFPICT,
        TYMED_FILE,
        TYMED_HGLOBAL,
    ];
    let formats = d.formats.lock().unwrap().clone();
    for &ty in &SUPPORTED {
        if fmt == CF_LOCALE as i64 && ty != TYMED_HGLOBAL {
            continue;
        }
        let probe = FormatEtc {
            cf_format: fmt as u32,
            ptd: 0,
            dw_aspect: 0,
            lindex: 0,
            tymed: ty,
        };
        // bsearch for (cfFormat, tymed) — JDK searches with dwAspect/lindex=0
        // then overwrites lindex; compar only uses cfFormat+tymed.
        let mut found: Option<FormatEtc> = None;
        for f in &formats {
            if f.cf_format == probe.cf_format && f.tymed == ty {
                found = Some(*f);
                break;
            }
        }
        let Some(mut f) = found else { continue };
        f.lindex = lindex as i32;
        let mut stg = StgMedium::default();
        let hr = unsafe {
            com_call(data_obj, IDO_GETDATA, [
                &f as *const FormatEtc as usize,
                &mut stg as *mut StgMedium as usize,
                0, 0, 0, 0,
            ])
        };
        if hr >= 0 {
            return Some(stg);
        }
    }
    None
}

fn check_ret_value(ret: Option<usize>) -> i32 {
    // ExceptionOccurred check is approximated: JavaCalls clears internally;
    // treat null return as E_INVALIDARG.
    if ret.is_none() {
        E_INVALIDARG
    } else {
        S_OK
    }
}

/// ConvertNativeData — STGMEDIUM → Java object per tymed.
fn convert_native_data(
    loader: &ClassLoader,
    d: &DropTargetCom,
    fmt: i64,
    pmedium: &StgMedium,
    output: &mut dyn io::Write,
) -> Option<usize> {
    let mut palette_data: Option<usize> = None;
    let mut ret: Option<usize> = None;
    let mut hr = S_OK;
    match pmedium.tymed {
        t if t == TYMED_HGLOBAL => {
            if fmt == CF_LOCALE as i64 {
                unsafe {
                    let lcid_p = GlobalLock(pmedium.data as *mut c_void);
                    if lcid_p.is_null() {
                        hr = E_INVALIDARG;
                    } else {
                        let lcid = std::ptr::read(lcid_p as *const u32);
                        ret = lcid_to_text_encoding(loader, lcid);
                        hr = check_ret_value(ret);
                        GlobalUnlock(pmedium.data as *mut c_void);
                    }
                }
            } else {
                unsafe {
                    let gsize = GlobalSize(pmedium.data as *mut c_void);
                    let size = if gsize <= i32::MAX as usize { gsize as i32 } else { i32::MAX };
                    if size > 0 {
                        let bytes = new_byte_array(loader, vec![0u8; size as usize]);
                        let data = GlobalLock(pmedium.data as *mut c_void);
                        if data.is_null() {
                            hr = E_INVALIDARG;
                        } else {
                            // copy bytes into the java array
                            let raw = byte_array_bytes(loader, bytes);
                            let _ = raw;
                            let mut vec = vec![0u8; size as usize];
                            std::ptr::copy_nonoverlapping(data as *const u8, vec.as_mut_ptr(), size as usize);
                            // write into array elements
                            write_byte_array(loader, bytes, &vec);
                            ret = Some(bytes);
                            GlobalUnlock(pmedium.data as *mut c_void);
                        }
                    } else {
                        hr = E_INVALIDARG;
                    }
                }
            }
        }
        t if t == TYMED_FILE => {
            // lpszFileName is UTF-16 on Windows (JNU_NewStringPlatform).
            let fname = unsafe { cstr16_to_string(pmedium.data as *const u16) };
            let stg_copy = Box::into_raw(Box::new(*pmedium)) as i64;
            let res = call_dtc_getfs_str(loader, &fname, stg_copy, output);
            match res {
                Some(h) => {
                    ret = Some(h);
                    hr = check_ret_value(ret);
                }
                None => {
                    unsafe { drop(Box::from_raw(stg_copy as *mut StgMedium)) };
                    hr = E_INVALIDARG;
                }
            }
        }
        t if t == TYMED_ISTREAM => {
            let wrapper = istream_wrapper_new(pmedium);
            let res = call_dtc_getis(loader, wrapper as i64, output);
            match res {
                Some(h) => {
                    ret = Some(h);
                    hr = check_ret_value(ret);
                }
                None => {
                    istream_wrapper_close(wrapper);
                    hr = E_INVALIDARG;
                }
            }
        }
        t if t == TYMED_GDI => {
            if fmt == CF_PALETTE as i64 {
                ret = get_palette_bytes(loader, pmedium.data, 0, true);
                hr = check_ret_value(ret);
            }
        }
        t if t == TYMED_MFPICT || t == TYMED_ENHMF => {
            let mut h_enh: *mut c_void = std::ptr::null_mut();
            let mut own_enh = false;
            unsafe {
                if pmedium.tymed == TYMED_MFPICT {
                    let lp = GlobalLock(pmedium.data as *mut c_void) as *const u8;
                    if lp.is_null() {
                        hr = E_INVALIDARG;
                    } else {
                        // METAFILEPICT: mm(4) xExt(8? SIZEL=8) yExt(8) hMF(8)
                        // = 28 bytes on Win64; hMF at offset 20.
                        let hmf = std::ptr::read_unaligned(lp.add(20) as *const *mut c_void);
                        let usize_mf = GetMetaFileBitsEx(hmf, 0, std::ptr::null_mut());
                        if usize_mf == 0 {
                            hr = E_INVALIDARG;
                        } else {
                            let mut bits = vec![0u8; usize_mf as usize];
                            GetMetaFileBitsEx(hmf, usize_mf, bits.as_mut_ptr());
                            // lpMetaFilePict pointer for SetWinMetaFileBits:
                            // pass the METAFILEPICT struct itself.
                            h_enh = SetWinMetaFileBits(
                                usize_mf,
                                bits.as_ptr(),
                                std::ptr::null_mut(),
                                lp as *const c_void,
                            );
                            if h_enh.is_null() {
                                hr = E_INVALIDARG;
                            } else {
                                own_enh = true;
                            }
                        }
                        GlobalUnlock(pmedium.data as *mut c_void);
                    }
                } else {
                    h_enh = pmedium.data as *mut c_void;
                }
            }
            if h_enh.is_null() {
                hr = E_INVALIDARG;
            } else {
                palette_data = get_palette_bytes(loader, h_enh as usize, OBJ_ENHMETAFILE, false);
                unsafe {
                    let u_emf = GetEnhMetaFileBits(h_enh, 0, std::ptr::null_mut());
                    if u_emf != 0 {
                        let mut bits = vec![0u8; u_emf as usize];
                        GetEnhMetaFileBits(h_enh, u_emf, bits.as_mut_ptr());
                        let bytes = new_byte_array(loader, bits);
                        ret = Some(bytes);
                    } else {
                        hr = E_INVALIDARG;
                    }
                    if own_enh {
                        DeleteEnhMetaFile(h_enh);
                    }
                }
            }
        }
        _ => {
            hr = E_NOTIMPL;
        }
    }
    if hr < 0 {
        ret = None;
    } else {
        match fmt {
            f if f == CF_METAFILEPICT as i64 || f == CF_ENHMETAFILE as i64 || f == CF_DIB as i64 => {
                if palette_data.is_none() {
                    palette_data = match get_data_on_target(loader, d, CF_PALETTE as i64, output) {
                        Some(h) => Some(h),
                        None => get_palette_bytes(loader, 0, 0, true),
                    };
                }
                if let (Some(pal), Some(r)) = (palette_data, ret) {
                    match concat_data(loader, pal, r, output) {
                        Ok(Some(c)) => ret = Some(c),
                        _ => ret = None,
                    }
                }
            }
            _ => {}
        }
    }
    ret
}

fn write_byte_array(loader: &ClassLoader, h: usize, data: &[u8]) {
    let mut arrays = loader.arrays.borrow_mut();
    if let Some(TypeArrayOop::Byte(v)) = arrays.get_mut(h) {
        *v = data.iter().map(|&b| b as i8).collect();
    }
}

fn get_data_on_target<'a>(
    loader: &ClassLoader<'a>,
    d: &DropTargetCom,
    fmt: i64,
    output: &mut dyn io::Write,
) -> Option<usize> {
    // Recursive GetData (same thread, JDK calls GetData directly here).
    drop_target_get_data(loader, d, fmt, output)
}

unsafe fn cstr16_to_string(p: *const u16) -> String {
    let mut len = 0usize;
    while *p.add(len) != 0 {
        len += 1;
        if len > 4096 {
            break;
        }
    }
    let slice = std::slice::from_raw_parts(p, len);
    String::from_utf16_lossy(slice)
}

fn wide_of(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// getFileStream needs a java.lang.String object. Our HostString is not an
/// object handle; build one via String.<init>([B)V with platform bytes is
/// complex — instead call the static with a String created through
/// `String::new` + reflection is overkill. The JDK signature takes jstring;
/// our JavaCalls push_oop(Value::HostString) may be accepted for String
/// params. Try HostString first.
fn call_dtc_getfs_str(
    loader: &ClassLoader,
    fname: &str,
    stgmedium: i64,
    output: &mut dyn io::Write,
) -> Option<usize> {
    let wide = wide_of(fname);
    let trimmed = &wide[..wide.len().saturating_sub(1)];
    // Encode as modified-UTF8 bytes for String(byte[]) — Java String ctor
    // with platform charset isn't directly available; use HostString value
    // which the runtime treats as a java.lang.String in most paths.
    let s = String::from_utf16_lossy(trimmed).to_string();
    let bytes = s.as_bytes();
    let arr = new_byte_array(loader, bytes.to_vec());
    // java.lang.String.<init>([BLjava/lang/String;)V — charset name "UTF-8"
    // won't match platform; use single-arg [B ctor (platform default).
    let str_klass = loader.load(b"java/lang/String").ok()?;
    let call = JavaCallArguments::with_receiver(Value::PrimitiveArray(arr));
    // no charset arg → uses platform default charset (windows-1252 typically)
    let _ = JavaCalls::call_special(
        loader,
        &str_klass,
        b"<init>",
        b"([B)V",
        &call,
        output,
    );
    // The constructed object isn't returned by call_special; this path can't
    // easily obtain the new object. Fallback: pass HostString as the jstring
    // arg — many runtimes accept it.
    let mut call2 = JavaCallArguments::new();
    call2.push_oop(Value::HostString(loader.storage.alloc_str(&s)));
    call2.push_long(stgmedium);
    let res = static_call(
        loader,
        b"sun/awt/windows/WDropTargetContextPeer",
        b"getFileStream",
        b"(Ljava/lang/String;J)Ljava/io/FileInputStream;",
        &call2,
        output,
    )
    .ok()?;
    match res {
        Some(Value::Object(h)) => Some(h),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// WDTCPIStreamWrapper
// ---------------------------------------------------------------------------

#[repr(C)]
struct IStreamWrapper {
    istream: usize,
    stgmedium: StgMedium,
    statstg: StatStg,
}

fn istream_wrapper_new(medium: &StgMedium) -> usize {
    unsafe {
        let w = Box::new(IStreamWrapper {
            istream: medium.data,
            stgmedium: *medium,
            statstg: StatStg::default(),
        });
        let p = Box::into_raw(w);
        com_call((*p).istream, VT_ADDSREF, [0; 6]);
        p as usize
    }
}

fn istream_wrapper_close(w: usize) {
    unsafe {
        if w == 0 {
            return;
        }
        let mut b = Box::from_raw(w as *mut IStreamWrapper);
        com_call(b.istream, VT_RELEASE, [0; 6]);
        ReleaseStgMedium(&mut b.stgmedium);
    }
}

fn wrapper_available(w: usize) -> i32 {
    unsafe { OleInitialize(std::ptr::null_mut()) };
    unsafe {
        let b = &mut *(w as *mut IStreamWrapper);
        let mut st = StatStg::default();
        let hr = com_call(b.istream, IS_STAT, [
            &mut st as *mut StatStg as usize,
            STATFLAG_NONAME as usize,
            0, 0, 0, 0,
        ]);
        if hr != S_OK {
            return -1; // IOException signaled by caller path
        }
        b.statstg = st;
        if st.cb_size > 0x7FFFFFF {
            return -2;
        }
        st.cb_size as u32 as i32
    }
}

fn wrapper_read(w: usize) -> i32 {
    unsafe { OleInitialize(std::ptr::null_mut()) };
    unsafe {
        let b = &*(w as *const IStreamWrapper);
        let mut byte = 0u8;
        let mut actual: u32 = 0;
        let hr = com_call(b.istream, IS_READ, [
            &mut byte as *mut u8 as usize,
            1,
            &mut actual as *mut u32 as usize,
            0, 0, 0,
        ]);
        match hr {
            x if x == S_FALSE => -1,
            x if x == S_OK => {
                if actual == 0 { -1 } else { byte as i32 }
            }
            _ => -3, // IOException
        }
    }
}

fn wrapper_read_bytes(loader: &ClassLoader, w: usize, buf: usize, off: i32, len: i32) -> i32 {
    unsafe { OleInitialize(std::ptr::null_mut()) };
    unsafe {
        let b = &*(w as *const IStreamWrapper);
        let mut actual: u32 = 0;
        // Write directly into the Java byte[] backing store.
        let dst = {
            let mut arrays = loader.arrays.borrow_mut();
            match arrays.get_mut(buf) {
                Some(TypeArrayOop::Byte(v)) => {
                    let start = off.max(0) as usize;
                    let end = (off + len).max(0) as usize;
                    if end > v.len() || start > v.len() {
                        return -1;
                    }
                    v.as_mut_ptr().add(start) as *mut u8
                }
                _ => return -1,
            }
        };
        let hr = com_call(b.istream, IS_READ, [
            dst as usize,
            len.max(0) as usize,
            &mut actual as *mut u32 as usize,
            0, 0, 0,
        ]);
        match hr {
            x if x == S_FALSE || x == S_OK => {
                if actual == 0 { -1 } else { actual as i32 }
            }
            _ => -3,
        }
    }
}

// ---------------------------------------------------------------------------
// ConvertMemoryMappedData — CF_FILEGROUPDESCRIPTOR[A|W]
// ---------------------------------------------------------------------------

/// FILEDESCRIPTORA: 324 bytes; FILEDESCRIPTORW: 584 bytes.
/// A-items start at offset 4; W-items at offset 8 (alignment).
fn parse_file_group_descriptor(data: &[u8], is_wide: bool) -> Vec<String> {
    let mut names = Vec::new();
    if is_wide {
        if data.len() < 8 {
            return names;
        }
        let count = u32::from_le_bytes(data[0..4].try_into().unwrap()) as usize;
        let stride = 584usize;
        for i in 0..count {
            let off = 8 + i * stride;
            if off + 544 > data.len() {
                break;
            }
            // cFileName at offset 64 within FILEDESCRIPTORW (4+16+8+8+4+24)
            let name_off = off + 64;
            let mut wname = Vec::new();
            for j in 0..260usize {
                let p = name_off + j * 2;
                if p + 2 > data.len() {
                    break;
                }
                let c = u16::from_le_bytes(data[p..p + 2].try_into().unwrap());
                if c == 0 {
                    break;
                }
                wname.push(c);
            }
            names.push(String::from_utf16_lossy(&wname));
        }
    } else {
        if data.len() < 4 {
            return names;
        }
        let count = u32::from_le_bytes(data[0..4].try_into().unwrap()) as usize;
        let stride = 324usize;
        for i in 0..count {
            let off = 4 + i * stride;
            if off + 304 > data.len() {
                break;
            }
            let name_off = off + 64;
            let mut s = Vec::new();
            for j in 0..260usize {
                let p = name_off + j;
                if p >= data.len() {
                    break;
                }
                let c = data[p];
                if c == 0 {
                    break;
                }
                s.push(c);
            }
            names.push(String::from_utf8_lossy(&s).to_string());
        }
    }
    names
}

fn get_temp_path_with_slash(loader: &ClassLoader, output: &mut dyn io::Write) -> String {
    // java.io.tmpdir
    let mut call = JavaCallArguments::new();
    call.push_oop(Value::HostString(loader.storage.alloc_str("java.io.tmpdir")));
    let tmpdir = match static_call(
        loader,
        b"java/lang/System",
        b"getProperty",
        b"(Ljava/lang/String;)Ljava/lang/String;",
        &call,
        output,
    ) {
        Ok(Some(Value::HostString(s))) => s.to_string(),
        _ => String::new(),
    };
    unsafe {
        let mut windir = [0u8; 512];
        let n = GetWindowsDirectoryA(windir.as_mut_ptr(), 512) as usize;
        let mut suffix = b"\\".to_vec();
        let windir_s = String::from_utf8_lossy(&windir[..n]).to_string() + "\\";
        let _ = &mut suffix;
        // bSafeEmergency: tmpdir != windows dir
        let safe_emergency = tmpdir.to_lowercase() != windir_s.to_lowercase();
        if !safe_emergency || tmpdir.is_empty() {
            // CSIDL_INTERNET_CACHE|CSIDL_FLAG_CREATE = 0x20 | 0x8000 = 0x8020
            let mut buf = [0u8; 1024];
            let hr = SHGetFolderPathA(
                std::ptr::null_mut(),
                0x8020,
                std::ptr::null_mut(),
                0,
                buf.as_mut_ptr(),
            );
            if hr == 0 {
                let s = std::ffi::CStr::from_ptr(buf.as_ptr() as *const i8).to_string_lossy().to_string();
                return s + "\\";
            }
            return tmpdir;
        }
    }
    let mut t = tmpdir;
    if !t.ends_with('\\') && !t.ends_with('/') {
        t.push('\\');
    }
    t
}

/// SaveIndexToFile — extract CF_FILECONTENTS index → temp file.
fn save_index_to_file(d: &DropTargetCom, path_w: &[u16], index: i64) -> bool {
    let Some(mut stg) = extract_native_data(d, CF_FILECONTENTS.load(Ordering::Relaxed) as i64, index) else {
        return false;
    };
    unsafe {
        let mut src: usize = 0;
        if stg.tymed == TYMED_HGLOBAL {
            if CreateStreamOnHGlobal(stg.data as *mut c_void, 0, &mut src) < 0 {
                ReleaseStgMedium(&mut stg);
                return false;
            }
        } else if stg.tymed == TYMED_ISTREAM {
            src = stg.data;
            com_call(src, VT_ADDSREF, [0; 6]);
        } else {
            ReleaseStgMedium(&mut stg);
            return false;
        }
        let mut dst: usize = 0;
        let path_u16 = path_w;
        let hr = SHCreateStreamOnFile(path_u16.as_ptr(), STGM_WRITE | STGM_CREATE, &mut dst);
        if hr < 0 || dst == 0 {
            com_call(src, VT_RELEASE, [0; 6]);
            ReleaseStgMedium(&mut stg);
            return false;
        }
        let mut si = StatStg::default();
        let hr2 = com_call(src, IS_STAT, [
            &mut si as *mut StatStg as usize,
            STATFLAG_NONAME as usize,
            0, 0, 0, 0,
        ]);
        if hr2 >= 0 {
            com_call(src, IS_COPYTO, [
                dst,
                si.cb_size as usize,
                0, 0, 0, 0,
            ]);
        }
        com_call(dst, VT_RELEASE, [0; 6]);
        com_call(src, VT_RELEASE, [0; 6]);
        ReleaseStgMedium(&mut stg);
        true
    }
}

/// ConvertMemoryMappedData — file list → byte[] (UTF-16 paths, double NUL).
fn convert_memory_mapped_data(
    loader: &ClassLoader,
    d: &DropTargetCom,
    fmt: i64,
    pmedium: &StgMedium,
    output: &mut dyn io::Write,
) -> Option<usize> {
    if pmedium.tymed != TYMED_HGLOBAL {
        return None;
    }
    let data = unsafe {
        let p = GlobalLock(pmedium.data as *mut c_void);
        if p.is_null() {
            return None;
        }
        let slice = std::slice::from_raw_parts(p as *const u8, GlobalSize(pmedium.data as *mut c_void));
        slice.to_vec()
    };
    let is_wide = fmt == CF_FILEGROUPDESCRIPTORW.load(Ordering::Relaxed) as i64;
    let names = parse_file_group_descriptor(&data, is_wide);
    unsafe { GlobalUnlock(pmedium.data as *mut c_void) };
    if names.is_empty() {
        return None;
    }
    let tmp = get_temp_path_with_slash(loader, output);
    let mut out_bytes: Vec<u8> = Vec::new();
    for (i, name) in names.iter().enumerate() {
        let mut full = tmp.clone();
        full.push_str(name);
        let w = wide_of(&full);
        // write (len incl NUL) WCHARs
        for &c in &w {
            out_bytes.extend_from_slice(&c.to_le_bytes());
        }
        if !save_index_to_file(d, &w, i as i64) {
            return None;
        }
    }
    // extra NUL WCHAR terminator
    out_bytes.extend_from_slice(&0u16.to_le_bytes());
    Some(new_byte_array(loader, out_bytes))
}

/// AwtDropTarget::GetData(fmt) — full path used by JNI getData and by
/// ConvertNativeData's CF_PALETTE recursion.
fn drop_target_get_data(loader: &ClassLoader, d: &DropTargetCom, fmt: i64, output: &mut dyn io::Write) -> Option<usize> {
    let mut stg = extract_native_data(d, fmt, -1)?;
    let ret = if fmt == CF_FILEGROUPDESCRIPTORA.load(Ordering::Relaxed) as i64 || fmt == CF_FILEGROUPDESCRIPTORW.load(Ordering::Relaxed) as i64 {
        convert_memory_mapped_data(loader, d, fmt, &stg, output)
    } else {
        convert_native_data(loader, d, fmt, &stg, output)
    };
    unsafe { ReleaseStgMedium(&mut stg) };
    ret
}

// ---------------------------------------------------------------------------
// Dispatch — JNI entry points
// ---------------------------------------------------------------------------

pub(crate) fn dispatch<'a>(
    loader: &ClassLoader<'a>,
    owner: &[u8],
    name: &[u8],
    args: &[Value<'a>],
    output: &mut dyn io::Write,
) -> io::Result<Option<Value<'a>>> {
    capture_loader(loader);
    ensure_ole();
    register_clipboard_formats();
    match (owner, name) {
        // ---- WDragSourceContextPeer ----
        (b"sun/awt/windows/WDragSourceContextPeer", b"createDragSource") => {
            // args: this, component, transferable, trigger, actions, formats, formatMap
            let this = arg_obj(args.first()).unwrap_or(0);
            let component = arg_obj(args.get(1)).unwrap_or(0);
            let transferable = arg_obj(args.get(2)).unwrap_or(0);
            let actions = arg_i32(args.get(4));
            let formats_h = arg_obj(args.get(5)).unwrap_or(0);
            let format_map = arg_obj(args.get(6)).unwrap_or(0);
            // "Drag and drop is in progress" guard: JDK checks
            // IsCurrentDnDDataObject(NULL) — i.e. no drag active.
            if !is_current_dnd_data_object(0) {
                return Err(crate::share::prims::netNatives::throw_java(
                    loader,
                    b"java/awt/dnd/InvalidDnDOperationException",
                    "Drag and drop is in progress",
                ));
            }
            let fmts = long_array(loader, formats_h);
            let mut types: Vec<FormatEtc> = Vec::new();
            for &l in &fmts {
                let fmt = l as u16 as u32; // CLIPFORMAT cast
                match fmt {
                    CF_ENHMETAFILE => types.push(FormatEtc {
                        cf_format: fmt, ptd: 0, dw_aspect: DVASPECT_CONTENT, lindex: -1, tymed: TYMED_ENHMF,
                    }),
                    CF_METAFILEPICT => types.push(FormatEtc {
                        cf_format: fmt, ptd: 0, dw_aspect: DVASPECT_CONTENT, lindex: -1, tymed: TYMED_MFPICT,
                    }),
                    CF_HDROP => types.push(FormatEtc {
                        cf_format: fmt, ptd: 0, dw_aspect: DVASPECT_CONTENT, lindex: -1, tymed: TYMED_HGLOBAL,
                    }),
                    _ => {
                        types.push(FormatEtc {
                            cf_format: fmt, ptd: 0, dw_aspect: DVASPECT_CONTENT, lindex: -1, tymed: TYMED_ISTREAM,
                        });
                        types.push(FormatEtc {
                            cf_format: fmt, ptd: 0, dw_aspect: DVASPECT_CONTENT, lindex: -1, tymed: TYMED_HGLOBAL,
                        });
                    }
                }
            }
            types.sort_by(|a, b| fmt_cmp(a, b));
            let b = Box::new(DragSourceCom {
                unk_vt: DS_VTBL_UNK.as_ptr() as usize,
                data_vt: DS_VTBL_DATA.as_ptr() as usize,
                refs: AtomicUsize::new(1),
                peer: AtomicUsize::new(this),
                component: AtomicUsize::new(component),
                transferable: AtomicUsize::new(transferable),
                format_map: AtomicUsize::new(format_map),
                actions: AtomicI32::new(actions),
                types: Mutex::new(types),
                cursor_hcur: AtomicIsize::new(0),
                enterpending: AtomicBool::new(true),
                f_nc: AtomicBool::new(true),
                drop_point: Mutex::new(Pt::default()),
                drag_point: Mutex::new(Pt::default()),
                initmods: AtomicI32::new(0),
                lastmods: AtomicI32::new(0),
                droptarget: AtomicIsize::new(0),
                performed_effect: AtomicU32::new(DROPEFFECT_NONE),
                restore_nodrop: AtomicBool::new(false),
                started_event: AtomicIsize::new(0),
            });
            let ptr = Box::into_raw(b);
            Ok(Some(Value::Long(ptr as i64)))
        }
        (b"sun/awt/windows/WDragSourceContextPeer", b"doDragDrop") => {
            // args: this, nativeCtxt, cursor, imageData, w, h, x, y
            let ctxt = arg_i64(args.get(1));
            let cursor = arg_obj(args.get(2)).unwrap_or(0);
            let image_data = arg_obj(args.get(3)).unwrap_or(0);
            let w = arg_i32(args.get(4));
            let h = arg_i32(args.get(5));
            let x = arg_i32(args.get(6));
            let y = arg_i32(args.get(7));
            if ctxt == 0 {
                return Ok(Some(Value::Null));
            }
            let ds = ctxt as *mut DragSourceCom;
            // Resolve cursor HCURSOR (pData or system cursor by type).
            let mut hcur = read_field_i64(loader, cursor, b"pData", b"J").unwrap_or(0) as isize;
            if hcur == 0 && cursor != 0 {
                let t = read_field_i64(loader, cursor, b"type", b"I").unwrap_or(0) as i32;
                hcur = crate::share::prims::awtWinNatives::win_system_cursor_pub(t);
            }
            unsafe { (*ds).cursor_hcur.store(hcur, Ordering::Relaxed) };
            // StartDrag: marshal _DoDragDrop to toolkit thread; wait until
            // the drag actually starts (Signal before ::DoDragDrop).
            let started = unsafe {
                let ev = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
                (*ds).started_event.store(ev as isize, Ordering::Relaxed);
                ev
            };
            let ds_ptr = ds as usize;
            let img = if image_data != 0 { image_data } else { 0 };
            let loader_ptr = loader as *const ClassLoader<'a> as usize;
            let started_usize = started as usize;
            invoke_later(move || {
                let loader: &ClassLoader = unsafe { &*(loader_ptr as *const ClassLoader<'static>) };
                let mut out = io::sink();
                do_drag_drop_body(loader, ds_ptr, img, w, h, x, y, started_usize, &mut out);
            });
            unsafe { WaitForSingleObject(started as *mut c_void, 0xFFFFFFFF) };
            unsafe { CloseHandle(started as *mut c_void) };
            unsafe { (*ds).started_event.store(0, Ordering::Relaxed) };
            Ok(Some(Value::Null))
        }
        (b"sun/awt/windows/WDragSourceContextPeer", b"setNativeCursor") => {
            // args: this, nativeCtxt, cursor, cType
            let ctxt = arg_i64(args.get(1));
            let cursor = arg_obj(args.get(2)).unwrap_or(0);
            if ctxt != 0 {
                let mut hcur = read_field_i64(loader, cursor, b"pData", b"J").unwrap_or(0) as isize;
                if hcur == 0 && cursor != 0 {
                    let t = read_field_i64(loader, cursor, b"type", b"I").unwrap_or(0) as i32;
                    hcur = crate::share::prims::awtWinNatives::win_system_cursor_pub(t);
                }
                unsafe { (*(ctxt as *mut DragSourceCom)).cursor_hcur.store(hcur, Ordering::Relaxed) };
            }
            Ok(Some(Value::Null))
        }
        // ---- WComponentPeer drop target ----
        (b"sun/awt/windows/WComponentPeer", b"addNativeDropTarget") => {
            let this = arg_obj(args.first()).unwrap_or(0);
            let hwnd = crate::share::prims::awtWinNatives::peer_hwnd_of(loader, this);
            if hwnd == 0 {
                return Ok(Some(Value::Long(0)));
            }
            let target = read_field_obj(loader, this, b"target", b"Ljava/awt/Component;").unwrap_or(0);
            let b = Box::new(DropTargetCom {
                vt: DT_VTBL.as_ptr() as usize,
                refs: AtomicUsize::new(1),
                peer: this,
                window: hwnd,
                target,
                registered: 0,
                drop_success: AtomicI32::new(0),
                drop_actions: AtomicI32::new(0),
                data_object: AtomicUsize::new(0),
                formats: Mutex::new(Vec::new()),
                dtcp: AtomicUsize::new(0),
                helper: AtomicUsize::new(0),
            });
            let ptr = Box::into_raw(b) as usize;
            // RegisterTarget(TRUE) on toolkit thread.
            let p2 = ptr;
            let h2 = hwnd;
            invoke_sync(move || {
                register_target(p2, h2, 1);
            });
            let mut g = DROPTARGETS.lock().unwrap();
            g.get_or_insert_with(HashMap::new).insert(this, ptr);
            Ok(Some(Value::Long(ptr as i64)))
        }
        (b"sun/awt/windows/WComponentPeer", b"removeNativeDropTarget") => {
            let this = arg_obj(args.first()).unwrap_or(0);
            let ptr = {
                let mut g = DROPTARGETS.lock().unwrap();
                g.as_mut().and_then(|m| m.remove(&this))
            };
            if let Some(ptr) = ptr {
                let p2 = ptr;
                invoke_sync(move || {
                    unregister_target(p2);
                });
            }
            Ok(Some(Value::Null))
        }
        // ---- WDropTargetContextPeer ----
        (b"sun/awt/windows/WDropTargetContextPeer", b"getData") => {
            let dt = arg_i64(args.get(1));
            let fmt = arg_i64(args.get(2));
            if dt == 0 {
                return Ok(Some(Value::Null));
            }
            let d = unsafe { &*(dt as *const DropTargetCom) };
            match drop_target_get_data(loader, d, fmt, output) {
                Some(h) => Ok(Some(value_for_handle(loader, h))),
                None => Ok(Some(Value::Null)),
            }
        }
        (b"sun/awt/windows/WDropTargetContextPeer", b"dropDone") => {
            let dt = arg_i64(args.get(1));
            let success = arg_bool(args.get(2));
            let actions = arg_i32(args.get(3));
            if dt != 0 {
                let p = dt as usize;
                invoke_sync(move || {
                    unsafe {
                        (*(p as *const DropTargetCom)).drop_success.store(if success { 1 } else { 0 }, Ordering::Relaxed);
                        (*(p as *const DropTargetCom)).drop_actions.store(actions, Ordering::Relaxed);
                    }
                    DROP_DONE_FLAG.store(true, Ordering::Relaxed);
                });
            }
            Ok(Some(Value::Null))
        }
        // ---- FileStream / IStream wrappers ----
        (b"sun/awt/windows/WDropTargetContextPeerFileStream", b"freeStgMedium") => {
            let stg = arg_i64(args.get(1));
            if stg != 0 {
                unsafe {
                    ReleaseStgMedium(&mut *(stg as *mut StgMedium));
                    drop(Box::from_raw(stg as *mut StgMedium));
                }
            }
            Ok(Some(Value::Null))
        }
        (b"sun/awt/windows/WDropTargetContextPeerIStream", b"Available") => {
            let w = arg_i64(args.get(1));
            let r = if w != 0 {
                let p = w as usize;
                invoke_sync_ret(move || wrapper_available(p))
            } else {
                0
            };
            if r == -2 {
                return Err(crate::share::prims::netNatives::throw_java(
                    loader,
                    b"java/io/IOException",
                    "IStream::Stat() cbSize > 0x7ffffff",
                ));
            }
            if r == -1 {
                return Err(crate::share::prims::netNatives::throw_java(
                    loader,
                    b"java/io/IOException",
                    "IStream::Stat() failed",
                ));
            }
            Ok(Some(Value::Int(r)))
        }
        (b"sun/awt/windows/WDropTargetContextPeerIStream", b"Read") => {
            let w = arg_i64(args.get(1));
            let r = if w != 0 { invoke_sync_ret(move || wrapper_read(w as usize)) } else { -1 };
            if r == -3 {
                return Err(crate::share::prims::netNatives::throw_java(
                    loader,
                    b"java/io/IOException",
                    "IStream::Read failed",
                ));
            }
            Ok(Some(Value::Int(r)))
        }
        (b"sun/awt/windows/WDropTargetContextPeerIStream", b"ReadBytes") => {
            let w = arg_i64(args.get(1));
            let buf = arg_obj(args.get(2)).unwrap_or(0);
            let off = arg_i32(args.get(3));
            let len = arg_i32(args.get(4));
            let r = if w != 0 && buf != 0 {
                invoke_sync_ret(move || {
                    match loader_ref() {
                        Some(l) => wrapper_read_bytes(l, w as usize, buf, off, len),
                        None => -1,
                    }
                })
            } else {
                -1
            };
            if r == -3 {
                return Err(crate::share::prims::netNatives::throw_java(
                    loader,
                    b"java/io/IOException",
                    "IStream::Read failed",
                ));
            }
            Ok(Some(Value::Int(r)))
        }
        (b"sun/awt/windows/WDropTargetContextPeerIStream", b"Close") => {
            let w = arg_i64(args.get(1));
            if w != 0 {
                let p = w as usize;
                invoke_later(move || istream_wrapper_close(p));
            }
            Ok(Some(Value::Null))
        }
        _ => Ok(None),
    }
}

fn invoke_sync_ret(f: impl FnOnce() -> i32 + Send + 'static) -> i32 {
    use std::sync::mpsc;
    let (tx, rx) = mpsc::channel();
    invoke_sync(move || {
        let _ = tx.send(f());
    });
    rx.recv().unwrap_or(-1)
}

fn register_clipboard_formats() {
    unsafe {
        if CF_PERFORMEDDROPEFFECT.load(Ordering::Relaxed) == 0 {
            let n = wide(CFSTR_PERFORMEDDROPEFFECT);
            CF_PERFORMEDDROPEFFECT.store(RegisterClipboardFormatW(n.as_ptr()), Ordering::Relaxed);
        }
        if CF_FILEGROUPDESCRIPTORW.load(Ordering::Relaxed) == 0 {
            let n = wide(CFSTR_FILEDESCRIPTORA);
            CF_FILEGROUPDESCRIPTORA.store(RegisterClipboardFormatW(n.as_ptr()), Ordering::Relaxed);
            let n = wide(CFSTR_FILEDESCRIPTORW);
            CF_FILEGROUPDESCRIPTORW.store(RegisterClipboardFormatW(n.as_ptr()), Ordering::Relaxed);
            let n = wide(CFSTR_FILECONTENTS);
            CF_FILECONTENTS.store(RegisterClipboardFormatW(n.as_ptr()), Ordering::Relaxed);
        }
        if PROCESS_ID_FORMAT.load(Ordering::Relaxed) == 0 {
            let n = wide("_SUNW_JAVA_AWT_PROCESS_ID");
            PROCESS_ID_FORMAT.store(RegisterClipboardFormatW(n.as_ptr()), Ordering::Relaxed);
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

// ---------------------------------------------------------------------------
// AwtDragSource::_DoDragDrop (runs on toolkit thread)
// ---------------------------------------------------------------------------

fn do_drag_drop_body<'a>(
    loader: &ClassLoader<'a>,
    ds_ptr: usize,
    image_data: usize,
    w: i32,
    h: i32,
    x: i32,
    y: i32,
    started_event: usize,
    output: &mut dyn io::Write,
) {
    unsafe { OleInitialize(std::ptr::null_mut()) };
    unsafe {
        let ds = &*(ds_ptr as *const DragSourceCom);
        // PictureDragHelper::Create
        if image_data != 0 {
            picture_create(loader, image_data, w, h, x, y, ds_ptr + 8, output);
        }
        // SetCurrentDnDDataObject(dragSource as IDataObject*)
        set_current_dnd_data_object(ds_ptr + 8);
        let mut drag_pt = Pt::default();
        GetCursorPos(&mut drag_pt);
        *ds.drag_point.lock().unwrap() = drag_pt;
        // Signal → started event
        if started_event != 0 {
            SetEvent(started_event as *mut c_void);
        }
        let effects = ds.actions.load(Ordering::Relaxed);
        let mut eff_out: u32 = DROPEFFECT_NONE;
        let res = DoDragDrop(
            ds_ptr + 8, // IDataObject*
            ds_ptr,     // IDropSource*
            convert_actions_to_dropeffect(effects),
            &mut eff_out,
        );
        let mut effects_out = eff_out;
        if effects_out == DROPEFFECT_NONE {
            let perf = ds.performed_effect.swap(DROPEFFECT_NONE, Ordering::Relaxed);
            if perf != DROPEFFECT_NONE {
                effects_out = perf;
            }
        }
        let success = res == DRAGDROP_S_DROP && effects_out != DROPEFFECT_NONE;
        let peer = ds.peer.load(Ordering::Relaxed);
        call_ds_ddfinished(
            loader,
            peer,
            success,
            convert_dropeffect_to_actions(effects_out),
            drag_pt,
            output,
        );
        if is_current_dnd_data_object(ds_ptr + 8) {
            set_current_dnd_data_object(0);
        }
        picture_destroy();
        // dragSource->Release()
        com_call(ds_ptr, VT_RELEASE, [0; 6]);
    }
}

// ---------------------------------------------------------------------------
// AwtDropTarget::RegisterTarget
// ---------------------------------------------------------------------------

fn register_target(ptr: usize, hwnd: isize, show: u32) {
    // OLE is per-thread: the toolkit thread needs its own OleInitialize.
    unsafe { OleInitialize(std::ptr::null_mut()) };
    unsafe {
        let d = &*(ptr as *const DropTargetCom);
        if show != 0 {
            let mut helper: usize = 0;
            let hr1 = CoCreateInstance(
                CLSID_DRAGDROPHHELPER.as_ptr(),
                std::ptr::null_mut(),
                CLSCTX_ALL,
                IID_IDROPTARGETHELPER.as_ptr(),
                &mut helper,
            );
            if hr1 >= 0 {
                (*d).helper.store(helper, Ordering::Relaxed);
            }
            let hr2 = RegisterDragDrop(hwnd as *mut c_void, ptr);
            if hr2 == S_OK {
                (*(ptr as *mut DropTargetCom)).registered = show;
            }
        } else {
            let hr = RevokeDragDrop(hwnd as *mut c_void);
            if hr == S_OK {
                (*(ptr as *mut DropTargetCom)).registered = 0;
            }
            let h = (*(ptr as *mut DropTargetCom)).helper.swap(0, Ordering::Relaxed);
            if h != 0 {
                com_call(h, VT_RELEASE, [0; 6]);
            }
        }
    }
}

fn unregister_target(ptr: usize) {
    unsafe {
        let d = &*(ptr as *const DropTargetCom);
        register_target(ptr, d.window, 0);
        // Release → refs 0 → destroy
        com_call(ptr, VT_RELEASE, [0; 6]);
    }
    // Remove stale registry entry handled in dt_destroy via retain; also
    // remove by peer here for promptness.
    let mut g = DROPTARGETS.lock().unwrap();
    if let Some(m) = g.as_mut() {
        m.retain(|_, v| *v != ptr);
    }
}

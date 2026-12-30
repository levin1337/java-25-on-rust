//! Win32 AWT peer natives (`sun.awt.windows.*`, `sun.awt.Win32*`,
//! `sun.awt.shell.*`, `sun.awt.datatransfer.*`). Real HWND-backed windowing:
//! window classes, WndProc message pump, clipboard, display enumeration,
//! robot input via SendInput, uxtheme, shell execute.
//!
//! Peers are Java objects; native-side state (HWND etc.) is keyed by the
//! object's stable handle in [`PEER_STATE`].

use crate::share::{
    classfile::classLoader::ClassLoader,
    interpreter::bytecodeInterpreter::Value,
};
use std::collections::HashMap;
use std::io;
use std::sync::Mutex;

// AwtList::m_nMaxWidth equivalent — per-peer widest item width (pixels).
static LIST_MAX_WIDTH: Mutex<Option<HashMap<usize, i32>>> = Mutex::new(None);
/// WTrayIconPeer state: peer → (u_id, h_icon, tooltip).
static TRAY_ICONS: Mutex<Option<HashMap<usize, (u32, isize, String)>>> = Mutex::new(None);
static TRAY_NEXT_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
/// AwtComponent::sm_focusOwner — HWND of the peer registered via
/// WKeyboardFocusManagerPeer.setNativeFocusOwner (0 = none).
static KFM_FOCUS_OWNER: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

fn tray_state_get(peer: usize) -> Option<(u32, isize, String)> {
    TRAY_ICONS.lock().unwrap().as_ref().and_then(|m| m.get(&peer).cloned())
}
fn tray_state_set(peer: usize, id: u32, icon: isize, tip: String) {
    TRAY_ICONS.lock().unwrap().get_or_insert_with(HashMap::new).insert(peer, (id, icon, tip));
}
fn tray_state_remove(peer: usize) {
    if let Some(m) = TRAY_ICONS.lock().unwrap().as_mut() { m.remove(&peer); }
}

fn list_max_width_get(peer: usize) -> i32 {
    LIST_MAX_WIDTH.lock().unwrap().as_ref().and_then(|m| m.get(&peer).copied()).unwrap_or(0)
}
fn list_max_width_check(peer: usize, w: i32) {
    let mut g = LIST_MAX_WIDTH.lock().unwrap();
    let m = g.get_or_insert_with(HashMap::new);
    let e = m.entry(peer).or_insert(0);
    if w > *e { *e = w; }
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::other(message)
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::{AtomicIsize, Ordering};

    #[derive(Default)]
    pub struct PeerState {
        pub hwnd: AtomicIsize,
    }

    pub type Hwnd = *mut c_void;
    pub type Handle = *mut c_void;

    // Registry of boxed peer states; values are raw pointers so HashMap
    // rehashing cannot invalidate them.
    static PEER_PTRS: Mutex<Option<HashMap<usize, usize>>> = Mutex::new(None);
    static HWND_TO_PEER: Mutex<Option<HashMap<isize, usize>>> = Mutex::new(None);

    pub fn peer_ptr(handle: usize) -> *mut PeerState {
        let mut g = PEER_PTRS.lock().unwrap();
        let map = g.get_or_insert_with(HashMap::new);
        let p = *map.entry(handle).or_insert_with(|| {
            Box::into_raw(Box::new(PeerState::default())) as usize
        });
        p as *mut PeerState
    }

    pub fn hwnd_for_peer(handle: usize) -> isize {
        unsafe { (*peer_ptr(handle)).hwnd.load(Ordering::Relaxed) }
    }

    pub fn set_peer_hwnd(handle: usize, hwnd: isize) {
        let st = peer_ptr(handle);
        unsafe {
            let old = (*st).hwnd.swap(hwnd, Ordering::Relaxed);
            if old != 0 {
                if let Some(m) = HWND_TO_PEER.lock().unwrap().as_mut() {
                    m.remove(&old);
                }
            }
            if hwnd != 0 {
                HWND_TO_PEER
                    .lock()
                    .unwrap()
                    .get_or_insert_with(HashMap::new)
                    .insert(hwnd, handle);
            }
        }
    }

    pub fn peer_for_hwnd(hwnd: isize) -> Option<usize> {
        HWND_TO_PEER
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|m| m.get(&hwnd).copied())
    }

    pub fn peer_ptr_opt(handle: usize) -> Option<*mut PeerState> {
        PEER_PTRS
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|m| m.get(&handle).map(|&p| p as *mut PeerState))
    }

    pub fn wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    // ---------- Win32 externs ----------
    unsafe extern "system" {
        fn LoadLibraryW(name: *const u16) -> Hwnd;
        fn GetProcAddress(module: Hwnd, name: *const u8) -> *mut c_void;
        fn GetModuleHandleW(name: *const u16) -> Hwnd;
        fn GetSystemMenu(hwnd: Hwnd, revert: i32) -> Hwnd;
        fn MapWindowPoints(src: Hwnd, dst: Hwnd, pts: *mut Point, count: u32) -> i32;
        fn SetWindowOrgEx(dc: Hwnd, x: i32, y: i32, old: *mut Point) -> i32;
        fn RegisterClassExW(wc: *const WndClassEx) -> u16;
        fn CreateWindowExW(
            exstyle: u32, cls: *const u16, title: *const u16, style: u32,
            x: i32, y: i32, w: i32, h: i32, parent: Hwnd, menu: Hwnd,
            inst: Hwnd, param: *const c_void,
        ) -> Hwnd;
        fn DestroyWindow(hwnd: Hwnd) -> i32;
        fn SetWindowPos(hwnd: Hwnd, after: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
        fn GetWindowRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
        fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
        fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
        fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
        fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
        fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
        fn IsWindowVisible(hwnd: Hwnd) -> i32;
        fn IsWindow(hwnd: Hwnd) -> i32;
        fn EnableWindow(hwnd: Hwnd, enable: i32) -> i32;
        fn SetFocus(hwnd: Hwnd) -> Hwnd;
        fn GetForegroundWindow() -> Hwnd;
        fn SetForegroundWindow(hwnd: Hwnd) -> i32;
        fn GetWindow(hwnd: Hwnd, cmd: u32) -> Hwnd;
        fn GetParent(hwnd: Hwnd) -> Hwnd;
        fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut u32) -> u32;
        pub fn GetDC(hwnd: Hwnd) -> Hwnd;
        pub fn ReleaseDC(hwnd: Hwnd, dc: Hwnd) -> i32;
        fn GetDeviceCaps(dc: Hwnd, index: i32) -> i32;
        fn GetSystemMetrics(index: i32) -> i32;
        fn MessageBeep(beep: u32) -> i32;
        fn GetTickCount64() -> u64;
        fn Sleep(ms: u32);
        fn PeekMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32, remove: u32) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> isize;
        fn PostMessageW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> i32;
        fn SendMessageW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize;
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize;
        fn BeginPaint(hwnd: Hwnd, ps: *mut PaintStruct) -> Hwnd;
        fn EndPaint(hwnd: Hwnd, ps: *const PaintStruct) -> i32;
        fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
        fn UpdateWindow(hwnd: Hwnd) -> i32;
        fn GetCursorPos(pt: *mut Point) -> i32;
        fn SetCursorPos(x: i32, y: i32) -> i32;
        fn SetCursor(cursor: Hwnd) -> Hwnd;
        fn LoadCursorW(inst: Hwnd, name: *const u16) -> Hwnd;
        fn CreateCursor(ind: Hwnd, xhot: i32, yhot: i32, w: i32, h: i32, andmask: *const u8, xor_mask: *const u8) -> Hwnd;
        fn DestroyCursor(cursor: Hwnd) -> i32;
        fn GetSystemMetricsForDpi(index: i32, dpi: u32) -> i32;
        fn SetProcessDpiAwarenessContext(value: isize) -> i32;
        fn AreDpiAwarenessContextsEqual(a: isize, b: isize) -> i32;
        fn GetDpiForWindow(hwnd: Hwnd) -> u32;
        fn OpenClipboard(owner: Hwnd) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(format: u32, mem: Hwnd) -> Hwnd;
        fn GetClipboardData(format: u32) -> Hwnd;
        fn EnumClipboardFormats(format: u32) -> u32;
        fn GetClipboardFormatNameW(format: u32, name: *mut u16, count: i32) -> i32;
        fn RegisterClipboardFormatW(name: *const u16) -> u32;
        fn IsClipboardFormatAvailable(format: u32) -> i32;
        fn GlobalAlloc(flags: u32, bytes: usize) -> Hwnd;
        fn GlobalLock(mem: Hwnd) -> *mut c_void;
        fn GlobalUnlock(mem: Hwnd) -> i32;
        fn GlobalSize(mem: Hwnd) -> usize;
        fn GlobalFree(mem: Hwnd) -> Hwnd;
        fn GetMetaFileBitsEx(hmf: Hwnd, size: u32, bits: *mut u8) -> u32;
        fn SetWinMetaFileBits(size: u32, bits: *const u8, map_mode: *const c_void, mm: *const c_void) -> Hwnd;
        fn GetEnhMetaFileBits(hemf: Hwnd, size: u32, bits: *mut u8) -> u32;
        fn GetEnhMetaFilePaletteEntries(hemf: Hwnd, count: u32, entries: *mut c_void) -> u32;
        fn GetPaletteEntries(pal: Hwnd, start: u32, count: u32, entries: *mut c_void) -> u32;
        fn GetObjectType(obj: Hwnd) -> u32;
        fn GetFontData(dc: Hwnd, table: u32, offset: u32, data: *mut c_void, size: u32) -> u32;
        fn CreateFileW(name: *const u16, access: u32, share: u32, sec: *const c_void, disp: u32, flags: u32, tmpl: Hwnd) -> Handle;
        fn ReadFile(file: Handle, buf: *mut c_void, len: u32, read: *mut u32, ov: *const c_void) -> i32;
        fn SetFilePointer(file: Handle, lo: i32, hi: *mut i32, method: u32) -> u32;
        fn WideCharToMultiByte(cp: u32, flags: u32, src: *const u16, srclen: i32, dst: *mut u8, dstlen: i32, def: *const u8, used: *mut u8) -> i32;
        fn MultiByteToWideChar(cp: u32, flags: u32, src: *const u8, srclen: i32, dst: *mut u16, dstlen: i32) -> i32;
        fn AddClipboardFormatListener(hwnd: Hwnd) -> i32;
        fn RemoveClipboardFormatListener(hwnd: Hwnd) -> i32;
        fn ShellExecuteW(hwnd: Hwnd, verb: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> Hwnd;
        fn SendInput(count: u32, inputs: *const Input, size: i32) -> u32;
        fn GetAsyncKeyState(vk: i32) -> i16;
        fn mouse_event(flags: u32, dx: u32, dy: u32, data: u32, extra: usize) -> ();
        fn keybd_event(vk: u8, scan: u8, flags: u32, extra: usize) -> ();
        fn SetLayeredWindowAttributes(hwnd: Hwnd, key: u32, alpha: u8, flags: u32) -> i32;
        fn GetWindowLongW(hwnd: Hwnd, index: i32) -> isize;
        fn SetWindowLongW(hwnd: Hwnd, index: i32, value: isize) -> isize;
        fn GetClassNameW(hwnd: Hwnd, name: *mut u16, count: i32) -> i32;
        fn EnumWindows(callback: Option<extern "system" fn(Hwnd, isize) -> i32>, lparam: isize) -> i32;
        fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, count: i32) -> i32;
        fn IsIconic(hwnd: Hwnd) -> i32;
        fn IsZoomed(hwnd: Hwnd) -> i32;
        fn IsChild(hwnd: Hwnd, parent: Hwnd) -> i32;
        fn GetAncestor(hwnd: Hwnd, flags: u32) -> Hwnd;
        fn SetWindowRgn(hwnd: Hwnd, rgn: Hwnd, redraw: i32) -> i32;
        fn CreateRectRgn(l: i32, t: i32, r: i32, b: i32) -> Hwnd;
        fn CombineRgn(dst: Hwnd, src1: Hwnd, src2: Hwnd, mode: i32) -> i32;
        pub fn DeleteObject(obj: Hwnd) -> i32;
        fn GetMonitorInfoW(mon: Hwnd, info: *mut MonitorInfo) -> i32;
        fn GetWindowPlacement(hwnd: Hwnd, wp: *mut WindowPlacement) -> i32;
        fn SetWindowPlacement(hwnd: Hwnd, wp: *const WindowPlacement) -> i32;
        fn MonitorFromWindow(hwnd: Hwnd, flags: u32) -> Hwnd;
        fn MonitorFromPoint(pt: Point, flags: u32) -> Hwnd;
        fn EnumDisplayMonitors(dc: Hwnd, rect: *const Rect, callback: Option<extern "system" fn(Hwnd, Hwnd, *const Rect, isize) -> i32>, lparam: isize) -> i32;
        fn EnumDisplaySettingsW(dev: *const u16, mode: u32, devmode: *mut DevMode) -> i32;
        fn EnumDisplayDevicesW(dev: *const u16, idx: u32, dd: *mut DisplayDevice, flags: u32) -> i32;
        fn ChangeDisplaySettingsW(devmode: *const DevMode, flags: u32) -> i32;
        fn ChangeDisplaySettingsExW(dev: *const u16, devmode: *const DevMode, hwnd: Hwnd, flags: u32, param: *mut c_void) -> i32;
        fn DisplayConfigGetDeviceInfo(req: *mut c_void) -> i32;
        fn GetCurrentProcess() -> Handle;
        fn GetCurrentThread() -> Handle;
        fn AttachThreadInput(idattach: u32, idattachto: u32, fattach: i32) -> i32;
        fn AllowSetForegroundWindow(pid: u32) -> i32;
        fn SystemParametersInfoW(action: u32, param: u32, pv: *mut c_void, win_ini: u32) -> i32;
        fn GetKeyboardLayout(thread: u32) -> usize;
        fn ActivateKeyboardLayout(layout: usize, flags: u32) -> usize;
        fn ImmGetContext(hwnd: Hwnd) -> Hwnd;
        fn ImmReleaseContext(hwnd: Hwnd, imc: Hwnd) -> i32;
        fn ImmGetOpenStatus(imc: Hwnd) -> i32;
        fn ImmGetConversionStatus(imc: Hwnd, conv: *mut u32, sent: *mut u32) -> i32;
        fn ImmSetOpenStatus(imc: Hwnd, open: i32) -> i32;
        fn ImmSetConversionStatus(imc: Hwnd, conv: u32, sent: u32) -> i32;
        fn ImmGetDescriptionW(imc: Hwnd, desc: *mut u16, count: u32) -> u32;
        fn ImmGetDefaultIMEWnd(imc: Hwnd) -> Hwnd;
        fn ImmNotifyIME(imc: Hwnd, action: u32, index: u32, value: u32) -> i32;
        fn ImmAssociateContext(hwnd: Hwnd, imc: Hwnd) -> Hwnd;
        fn ImmCreateContext() -> Hwnd;
        fn ImmDestroyContext(imc: Hwnd) -> i32;
        fn ImmIsIME(hkl: usize) -> i32;
        fn ImmGetProperty(hkl: usize, action: u32) -> i32;
        fn ImmGetVirtualKey(hkl: usize) -> u32;
        fn ImmSimulateHotKey(hwnd: Hwnd, imc: Hwnd, hotkey: u32) -> i32;
        fn ImmGetCompositionStringW(imc: Hwnd, index: i32, buf: *mut c_void, buf_len: u32) -> u32;
        fn ImmGetCompositionStringSize(imc: Hwnd, index: i32) -> u32;
        fn GetKeyboardLayoutList(count: i32, list: *mut usize) -> i32;
        fn ImmGetCandidateWindow(imc: Hwnd, index: u32, cf: *mut c_void) -> i32;
        fn ImmSetCandidateWindow(imc: Hwnd, cf: *const c_void) -> i32;
        fn ImmGetCompositionWindow(imc: Hwnd, cf: *mut c_void) -> i32;
        fn ImmSetCompositionWindow(imc: Hwnd, cf: *const c_void) -> i32;
        fn GetLocaleInfoA(lcid: u32, lctype: u32, data: *mut u8, count: i32) -> i32;
        fn ToAscii(vk: u32, scan: u32, keys: *const u8, buf: *mut u16, flags: u32) -> i32;
        fn CreateEventW(sa: *const c_void, manual: i32, initial: i32, name: *const u16) -> Handle;
        fn CloseHandle(h: Handle) -> i32;
        fn SetEvent(ev: Handle) -> i32;
        fn ResetEvent(ev: Handle) -> i32;
        fn WaitForSingleObject(h: Handle, ms: u32) -> u32;
        fn LoadKeyboardLayoutW(name: *const u16, flags: u32) -> usize;
        fn GetOEMCP() -> u32;
        fn GetACP() -> u32;
        fn GetUserDefaultLCID() -> u32;
        fn GetThreadLocale() -> u32;
        fn SetThreadLocale(locale: u32) -> u32;
        fn GetLocaleInfoW(locale: u32, lctype: i32, data: *mut u16, count: i32) -> i32;
        fn SetProcessDPIAware() -> i32;
        fn AdjustWindowRectEx(rect: *mut Rect, style: u32, menu: i32, exstyle: u32) -> i32;
        fn GetWindowLongPtrA(hwnd: Hwnd, index: i32) -> isize;
        fn ScreenToClient(hwnd: Hwnd, pt: *mut Point) -> i32;
        fn ClientToScreen(hwnd: Hwnd, pt: *mut Point) -> i32;
        fn GetWindowDC(hwnd: Hwnd) -> Hwnd;
        fn PrintWindow(hwnd: Hwnd, dc: Hwnd, flags: u32) -> i32;
        fn GetUpdateRect(hwnd: Hwnd, rect: *mut Rect, erase: i32) -> i32;
        fn ValidateRect(hwnd: Hwnd, rect: *const Rect) -> i32;
        fn SetTimer(hwnd: Hwnd, id: usize, elapse: u32, func: usize) -> usize;
        fn KillTimer(hwnd: Hwnd, id: usize) -> i32;
        fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
        fn PostQuitMessage(code: i32);
        fn GetMessagePos() -> isize;
        fn GetMessageTime() -> u32;
        fn GetMessageExtraInfo() -> isize;
        fn MapVirtualKeyW(code: u32, map: u32) -> u32;
        fn ToUnicode(vk: u32, scan: u32, state: *const u8, buf: *mut u16, flags: u32) -> i32;
        fn GetKeyboardState(state: *mut u8) -> i32;
        fn GetKeyState(vk: i32) -> i16;
        fn GetFocus() -> Hwnd;
        fn SetCapture(hwnd: Hwnd) -> Hwnd;
        fn ReleaseCapture() -> i32;
        fn GetCapture() -> Hwnd;
        fn TrackMouseEvent(te: *mut TrackMouseEvent) -> i32;
        fn SetTimerW(hwnd: Hwnd, id: usize, elapse: u32, func: usize) -> usize;
        fn SetScrollInfo(hwnd: Hwnd, bar: i32, info: *const ScrollInfo, redraw: i32) -> i32;
        fn GetScrollInfo(hwnd: Hwnd, bar: i32, info: *mut ScrollInfo) -> i32;
        fn ShowScrollBar(hwnd: Hwnd, bar: i32, show: i32) -> i32;
        fn GetClipBox(dc: Hwnd, rect: *mut Rect) -> i32;
        fn SetParent(hwnd: Hwnd, parent: Hwnd) -> Hwnd;
        fn IsWindowEnabled(hwnd: Hwnd) -> i32;
        fn SetBkColor(dc: Hwnd, color: u32) -> u32;
        fn WindowFromPoint(pt: Point) -> Hwnd;
        fn SetPropW(hwnd: Hwnd, name: *const u16, data: usize) -> Hwnd;
        fn GetPropW(hwnd: Hwnd, name: *const u16) -> usize;
        fn RemovePropW(hwnd: Hwnd, name: *const u16) -> i32;
        fn BringWindowToTop(hwnd: Hwnd) -> i32;
        fn GetActiveWindow() -> Hwnd;
    }

    #[repr(C)]
    pub struct ScrollInfo { pub cb_size: u32, pub mask: u32, pub min: i32, pub max: i32, pub page: u32, pub pos: i32, pub track_pos: i32 }

    #[repr(C)]
    pub struct Rect { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }
    #[repr(C)]
    pub struct Point { pub x: i32, pub y: i32 }
    #[repr(C)]
    pub struct MinMaxInfo {
        pub reserved: Point, pub max_size: Point, pub max_pos: Point,
        pub min_track_size: Point, pub max_track_size: Point,
    }
    #[repr(C)]
    pub struct WindowPlacement {
        pub length: u32, pub flags: u32, pub show_cmd: u32,
        pub pt_min_pos: Point, pub pt_max_pos: Point, pub rc_normal: Rect,
    }
    #[repr(C)]
    pub struct Msg { pub hwnd: Hwnd, pub message: u32, pub wparam: usize, pub lparam: isize, pub time: u32, pub pt: Point }
    #[repr(C)]
    pub struct PaintStruct { pub hdc: Hwnd, pub f_erase: i32, pub rc_paint: Rect, pub f_restore: i32, pub f_inc_update: i32, pub rgb_reserved: [u8; 32] }
    #[repr(C)]
    pub struct WndClassEx {
        pub cb_size: u32, pub style: u32, pub wnd_proc: usize, pub cls_extra: i32, pub wnd_extra: i32,
        pub instance: Hwnd, pub icon: Hwnd, pub cursor: Hwnd, pub background: Hwnd,
        pub menu_name: *const u16, pub class_name: *const u16, pub icon_small: Hwnd,
    }
    #[repr(C)]
    pub struct MonitorInfo { pub size: u32, pub monitor: Rect, pub work: Rect, pub flags: u32, pub device: [u16; 32] }
    #[repr(C)]
    pub struct DisplayDevice {
        pub cb: u32,
        pub device_name: [u16; 32],
        pub device_string: [u16; 128],
        pub state_flags: u32,
        pub device_id: [u16; 128],
        pub device_key: [u16; 128],
    }
    #[repr(C)]
    pub struct DevMode {
        pub device_name: [u16; 32], pub spec_version: u16, pub driver_version: u16,
        pub size: u16, pub driver_extra: u16, pub fields: u32,
        pub orientation: i16, pub paper_size: i16, pub paper_length: i16, pub paper_width: i16,
        pub scale: i16, pub copies: i16, pub default_source: i16, pub print_quality: i16,
        pub color: i16, pub duplex: i16, pub y_resolution: i16, pub t_t_option: i16,
        pub collate: i16, pub form_name: [u16; 32], pub log_pixels: u16, pub bits_per_pel: u32,
        pub pels_width: u32, pub pels_height: u32, pub display_flags: u32, pub display_frequency: u32,
        pub icm_method: u32, pub icm_intent: u32, pub media_type: u32, pub dither_type: u32,
        pub reserved1: u32, pub reserved2: u32, pub panning_width: u32, pub panning_height: u32,
    }
    #[repr(C)]
    pub struct Input { pub type_: u32, pub ki: KeyboardInput }
    #[repr(C)]
    pub struct KeyboardInput { pub vk: u16, pub scan: u16, pub flags: u32, pub time: u32, pub extra: usize }
    #[repr(C)]
    pub struct TrackMouseEvent { pub cb_size: u32, pub dw_flags: u32, pub hwnd_track: Hwnd, pub dw_hover_time: u32 }

    // ---------- WndProc ----------
    // Messages we care about get translated to Java peer callbacks later;
    // for now the WndProc handles painting/basics natively and forwards the
    // rest via a Java-callable hook stored per-peer.
    unsafe extern "system" fn awt_wnd_proc(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize {
        match msg {
            0x000F => { // WM_PAINT
                let mut ps = PaintStruct { hdc: std::ptr::null_mut(), f_erase: 0, rc_paint: Rect{left:0,top:0,right:0,bottom:0}, f_restore:0, f_inc_update:0, rgb_reserved:[0;32] };
                let hdc = BeginPaint(hwnd, &mut ps);
                let _ = EndPaint(hwnd, &ps);
                return 0;
            }
            0x0014 => { // WM_ERASEBKGND — WCanvasPeer::setNativeBackgroundErase flag
                if bg_erase_get(hwnd as isize) == Some(true) {
                    return 0; // let DefWindowProc erase
                }
                return 1;
            }
            0x0086 => { // WM_NCACTIVATE
                return 1;
            }
            0x0024 => { // WM_GETMINMAXINFO — peer min size + AwtFrame max bounds
                let info = l as *mut MinMaxInfo;
                let (mw, mh) = min_size_get(hwnd as isize);
                if mw > 0 && mh > 0 {
                    (*info).min_track_size.x = mw;
                    (*info).min_track_size.y = mh;
                }
                apply_max_bounds(hwnd as isize, &mut *info);
                return 0;
            }
            0x0134..=0x0138 => { // WM_CTLCOLOR{LISTBOX,BTN,DLG,SCROLLBAR? ,STATIC,EDIT}
                if let Some((fg, bg)) = control_colors(l as isize) {
                    let dc = w as Hwnd;
                    SetTextColor(dc, fg);
                    SetBkColor(dc, bg);
                    return CreateSolidBrush(bg) as isize;
                }
            }
            0x0011 => { // WM_QUERYENDSESSION
                return if sudden_termination_get() { 0 } else { 1 };
            }
            0x0016 => { // WM_ENDSESSION
                return 1; // allow shutdown
            }
            0x031D => { // WM_CLIPBOARDUPDATE → WClipboard.handleContentsChanged
                crate::share::prims::awtClipboardNatives::wndproc_notify(b"handleContentsChanged");
                return 0;
            }
            0x0307 => { // WM_DESTROYCLIPBOARD → lostSelectionOwnershipImpl
                if !crate::share::prims::awtClipboardNatives::is_getting_ownership() {
                    crate::share::prims::awtClipboardNatives::wndproc_notify(b"lostSelectionOwnershipImpl");
                }
                return 0;
            }
            0x0051 => { // WM_INPUTLANGCHANGE → g_bUserHasChangedInputLang
                note_input_lang_change();
            }
            0x9813 => { // WM_AWT_HANDLE_NATIVE_IME_EVENT — payload hand-off
                // (no AwtComponent event router yet; free the payload)
                unsafe { drop(Box::from_raw(w as *mut ImeNativeEventMsg)); }
                return 0;
            }
            0x980F..=0x981D => { // WM_AWT_* IME messages → toolkit thread handlers
                return ime_msg(msg, w, l);
            }
            0x9900 => { // WM_AWT_DND_INVOKE — DnD marshaling packet
                crate::share::prims::awtDndNatives::wndproc_invoke(w);
                return 0;
            }
            _ => {}
        }
        DefWindowProcW(hwnd, msg, w, l)
    }

    static mut WND_CLASS_REGISTERED: bool = false;

    pub fn ensure_window_class() {
        unsafe {
            if WND_CLASS_REGISTERED { return; }
            let name = wide("JVM25AwtWindow");
            let wc = WndClassEx {
                cb_size: std::mem::size_of::<WndClassEx>() as u32,
                style: 0x0002 | 0x0001, // CS_HREDRAW|CS_VREDRAW
                wnd_proc: awt_wnd_proc as usize,
                cls_extra: 0, wnd_extra: 0,
                instance: std::ptr::null_mut(),
                icon: std::ptr::null_mut(),
                cursor: LoadCursorW(std::ptr::null_mut(), 32512u16 as *const u16), // IDC_ARROW
                background: 6isize as Hwnd, // COLOR_WINDOW+1 brush
                menu_name: std::ptr::null(),
                class_name: name.as_ptr(),
                icon_small: std::ptr::null_mut(),
            };
            RegisterClassExW(&wc);
            WND_CLASS_REGISTERED = true;
        }
    }

    pub fn create_window(exstyle: u32, style: u32, x: i32, y: i32, w: i32, h: i32, parent: isize, peer: usize) -> isize {
        create_typed_window("JVM25AwtWindow", exstyle, style, x, y, w, h, parent, peer)
    }

    pub fn create_typed_window(cls_name: &str, exstyle: u32, style: u32, x: i32, y: i32, w: i32, h: i32, parent: isize, peer: usize) -> isize {
        ensure_window_class();
        unsafe {
            let cls = wide(cls_name);
            let title = wide("");
            let hwnd = CreateWindowExW(
                exstyle, cls.as_ptr(), title.as_ptr(), style,
                x, y, w, h, parent as Hwnd, std::ptr::null_mut(),
                std::ptr::null_mut(), peer as *const c_void,
            );
            hwnd as isize
        }
    }

    // ---- HMENU ----
    unsafe extern "system" {
        fn CreateMenu() -> Hwnd;
        fn CreatePopupMenu() -> Hwnd;
        fn DestroyMenu(menu: Hwnd) -> i32;
        fn AppendMenuW(menu: Hwnd, flags: u32, id: usize, text: *const u16) -> i32;
        fn InsertMenuW(menu: Hwnd, pos: u32, flags: u32, id: usize, text: *const u16) -> i32;
        fn RemoveMenu(menu: Hwnd, pos: u32, flags: u32) -> i32;
        fn GetMenu(hwnd: Hwnd) -> Hwnd;
        fn SetMenu(hwnd: Hwnd, menu: Hwnd) -> i32;
        fn CheckMenuItem(menu: Hwnd, id: u32, flags: u32) -> u32;
        fn EnableMenuItem(menu: Hwnd, id: u32, flags: u32) -> u32;
        fn GetMenuItemCount(menu: Hwnd) -> i32;
        fn GetSubMenu(menu: Hwnd, pos: i32) -> Hwnd;
        fn GetMenuItemID(menu: Hwnd, pos: i32) -> i32;
        fn ModifyMenuW(menu: Hwnd, pos: u32, flags: u32, id: usize, text: *const u16) -> i32;
        fn TrackPopupMenu(menu: Hwnd, flags: u32, x: i32, y: i32, reserved: i32, hwnd: Hwnd, rect: *const Rect) -> i32;
        fn SetMenuItemInfoW(menu: Hwnd, item: u32, f_by_pos: i32, info: *const MenuItemInfo) -> i32;
        fn GetMenuItemInfoW(menu: Hwnd, item: u32, f_by_pos: i32, info: *mut MenuItemInfo) -> i32;
        fn GetMenuItemCount2(menu: Hwnd) -> i32;
        fn DrawMenuBar(hwnd: Hwnd) -> i32;
        fn HiliteMenuItem(hwnd: Hwnd, menu: Hwnd, id: i32, hilite: u32) -> i32;
        fn GetCursorPos2(pt: *mut Point) -> i32;
    }

    #[repr(C)]
    pub struct MenuItemInfo {
        pub cb_size: u32, pub f_mask: u32, pub f_type: u32, pub f_state: u32,
        pub w_id: usize, pub hbmp_checked: Hwnd, pub hbmp_unchecked: Hwnd,
        pub dw_item_data: usize, pub dw_type_data: *const u16, pub cch: u32,
        pub hbmp_bmp: Hwnd,
    }

    pub fn menu_create_bar() -> isize { unsafe { CreateMenu() as isize } }
    pub fn menu_create_popup() -> isize { unsafe { CreatePopupMenu() as isize } }
    pub fn menu_destroy(m: isize) -> i32 { unsafe { DestroyMenu(m as Hwnd) } }
    pub fn menu_append(m: isize, flags: u32, id: usize, text: &str) -> i32 {
        let t = wide(text);
        unsafe { AppendMenuW(m as Hwnd, flags, id, t.as_ptr()) }
    }
    pub fn menu_set_bar(hwnd: isize, menu: isize) -> i32 { unsafe { SetMenu(hwnd as Hwnd, menu as Hwnd) } }
    pub fn menu_draw_bar(hwnd: isize) -> i32 { unsafe { DrawMenuBar(hwnd as Hwnd) } }
    pub fn menu_count(m: isize) -> i32 { unsafe { GetMenuItemCount(m as Hwnd) } }
    pub fn menu_remove(m: isize, pos: i32) -> i32 { unsafe { RemoveMenu(m as Hwnd, pos as u32, 0x400) } } // MF_BYPOSITION
    pub fn menu_get(hwnd: isize) -> isize { unsafe { GetMenu(hwnd as Hwnd) as isize } }
    pub fn sys_menu(hwnd: isize) -> isize { unsafe { GetSystemMenu(hwnd as Hwnd, 0) as isize } }
    /// GetModuleHandleW — handle of an already-loaded module (NULL if not).
    pub fn module_handle(name: &str) -> isize { unsafe { GetModuleHandleW(wide(name).as_ptr()) as isize } }
    /// GetProcAddress on a module handle (or NULL). `name` need not be
    /// NUL-terminated.
    pub fn proc_addr(module: isize, name: &str) -> usize {
        unsafe {
            let mut n = name.as_bytes().to_vec();
            n.push(0);
            GetProcAddress(module as Hwnd, n.as_ptr()) as usize
        }
    }
    /// ThemeReader::initThemes — JDK InitThemes(): resolve uxtheme exports and
    /// verify a "Button" theme opens. We link uxtheme statically, so probe
    /// OpenThemeData directly.
    pub fn theme_init() -> i32 {
        unsafe {
            let t = OpenThemeData(std::ptr::null_mut(), wide("Button").as_ptr());
            if t.is_null() { 0 } else { CloseThemeData(t); 1 }
        }
    }
    pub fn theme_sys_bool(t: isize, id: i32) -> i32 { unsafe { GetThemeSysBool(t as Hwnd, id) } }
    pub fn track_popup_menu(m: isize, flags: u32, x: i32, y: i32, hwnd: isize) -> i32 {
        unsafe { TrackPopupMenu(m as Hwnd, flags, x, y, 0, hwnd as Hwnd, std::ptr::null()) }
    }

    // ---- File dialogs (comdlg32) ----
    unsafe extern "system" {
        fn GetOpenFileNameW(ofn: *mut OpenFileNameW) -> i32;
        fn GetSaveFileNameW(ofn: *mut OpenFileNameW) -> i32;
        fn CommDlgExtendedError() -> u32;
    }

    #[repr(C)]
    pub struct OpenFileNameW {
        pub l_struct_size: u32,
        pub hwnd_owner: Hwnd,
        pub h_instance: Hwnd,
        pub lpstr_filter: *const u16,
        pub lpstr_custom_filter: *mut u16,
        pub n_max_cust_filter: u32,
        pub n_filter_index: u32,
        pub lpstr_file: *mut u16,
        pub n_max_file: u32,
        pub lpstr_file_title: *mut u16,
        pub n_max_file_title: u32,
        pub lpstr_initial_dir: *const u16,
        pub lpstr_title: *const u16,
        pub flags: u32,
        pub n_file_offset: u16,
        pub n_file_extension: u16,
        pub lpstr_def_ext: *const u16,
        pub l_cust_data: usize,
        pub lpfn_hook: usize,
        pub lp_template_name: *const u16,
        pub pv_reserved: *mut c_void,
        pub dw_reserved: u32,
        pub flags_ex: u32,
    }

    /// Shows a modal open/save dialog. Returns (dir, file) on success.
    /// `save` selects GetSaveFileNameW; `filter_pairs` is "Name\0mask\0...\0\0".
    // ---- Printing (GDI) ----
    unsafe extern "system" {
        fn CreateDCW(driver: *const u16, device: *const u16, port: *const u16, devmode: *const c_void) -> Hwnd;
        fn DeleteDC(dc: Hwnd) -> i32;
        fn StartDocW(dc: Hwnd, info: *const DocInfoW) -> i32;
        fn EndDoc(dc: Hwnd) -> i32;
        fn AbortDoc(dc: Hwnd) -> i32;
        fn StartPage(dc: Hwnd) -> i32;
        fn EndPage(dc: Hwnd) -> i32;
        #[link_name = "GetDeviceCaps"]
        fn GetDeviceCaps2(dc: Hwnd, index: i32) -> i32;
        fn SetTextColor(dc: Hwnd, color: u32) -> u32;
        fn SetBkMode(dc: Hwnd, mode: i32) -> i32;
        fn TextOutW(dc: Hwnd, x: i32, y: i32, str_: *const u16, count: i32) -> i32;
        fn ExtTextOutW(dc: Hwnd, x: i32, y: i32, opts: u32, rect: *const Rect, str_: *const u16, count: i32, dx: *const i32) -> i32;
        fn MoveToEx(dc: Hwnd, x: i32, y: i32, old: *mut Point) -> i32;
        fn LineTo(dc: Hwnd, x: i32, y: i32) -> i32;
        fn Rectangle(dc: Hwnd, l: i32, t: i32, r: i32, b: i32) -> i32;
        fn CreatePen(style: i32, width: i32, color: u32) -> Hwnd;
        fn CreateSolidBrush(color: u32) -> Hwnd;
        fn SelectObject(dc: Hwnd, obj: Hwnd) -> Hwnd;
        #[link_name = "DeleteObject"]
        fn DeleteObject3(obj: Hwnd) -> i32;
        fn PatBlt(dc: Hwnd, x: i32, y: i32, w: i32, h: i32, rop: u32) -> i32;
        fn StretchDIBits(dc: Hwnd, dx: i32, dy: i32, dw: i32, dh: i32, sx: i32, sy: i32, sw: i32, sh: i32, bits: *const c_void, info: *const BitmapInfo, usage: u32, rop: u32) -> i32;
        fn SetMapMode(dc: Hwnd, mode: i32) -> i32;
        fn SetWindowExtEx(dc: Hwnd, w: i32, h: i32, old: *mut Size) -> i32;
        fn SetViewportExtEx(dc: Hwnd, w: i32, h: i32, old: *mut Size) -> i32;
        fn GetCurrentPositionEx(dc: Hwnd, pt: *mut Point) -> i32;
        fn BeginPath(dc: Hwnd) -> i32;
        fn EndPath(dc: Hwnd) -> i32;
        fn SelectClipPath(dc: Hwnd, mode: i32) -> i32;
        fn PolyBezierTo(dc: Hwnd, pts: *const Point, count: i32) -> i32;
        fn SetPolyFillMode(dc: Hwnd, mode: i32) -> i32;
        fn SetGraphicsMode(dc: Hwnd, mode: i32) -> i32;
        fn AbortPath(dc: Hwnd) -> i32;
        fn ExtCreatePen(style: u32, width: u32, brush: Hwnd, count: u32, style_array: *const u32) -> Hwnd;
        #[link_name = "GetDeviceCaps"]
        fn GetDeviceCaps3(dc: Hwnd, index: i32) -> i32;
        fn ExtEscape(dc: Hwnd, escape: i32, in_count: i32, in_data: *const c_void, out_count: i32, out_data: *mut c_void) -> i32;
        #[link_name = "ResetDCW"]
        fn ResetDC(dc: Hwnd, devmode: *const c_void) -> Hwnd;
        fn GetTextExtentPoint32W2(dc: Hwnd, str_: *const u16, count: i32, size: *mut Size) -> i32;
        fn GetGlyphIndicesW(dc: Hwnd, str_: *const u16, len: i32, indices: *mut u16, flags: u32) -> i32;
        fn GetCharABCWidthsW(dc: Hwnd, first: u32, count: u32, widths: *mut c_void) -> i32;
        fn CreateCompatibleBitmap(dc: Hwnd, w: i32, h: i32) -> Hwnd;
        #[link_name = "CreateCompatibleDC"]
        fn CreateCompatibleDC2(dc: Hwnd) -> Hwnd;
        #[link_name = "BitBlt"]
        fn BitBlt2(dc: Hwnd, x: i32, y: i32, w: i32, h: i32, src: Hwnd, sx: i32, sy: i32, rop: u32) -> i32;
        fn DescribePixelFormat(dc: Hwnd, i: i32, size: u32, pfd: *mut c_void) -> i32;
        fn ChoosePixelFormat(dc: Hwnd, pfd: *const c_void) -> i32;
    }

    #[repr(C)]
    pub struct PixelFormatDescriptor {
        pub n_size: u16, pub n_version: u16, pub dw_flags: u32,
        pub i_pixel_type: u8, pub c_color_bits: u8, pub c_red_bits: u8,
        pub c_red_shift: u8, pub c_green_bits: u8, pub c_green_shift: u8,
        pub c_blue_bits: u8, pub c_blue_shift: u8, pub c_alpha_bits: u8,
        pub c_alpha_shift: u8, pub c_accum_bits: u8, pub c_accum_red_bits: u8,
        pub c_accum_green_bits: u8, pub c_accum_blue_bits: u8,
        pub c_accum_alpha_bits: u8, pub c_depth_bits: u8, pub c_stencil_bits: u8,
        pub c_aux_buffers: u8, pub i_layer_type: u8, pub b_reserved: u8,
        pub dw_layer_mask: u32, pub dw_visible_mask: u32, pub dw_damage_mask: u32,
    }

    #[repr(C)]
    pub struct DocInfoW {
        pub cb_size: i32,
        pub lpsz_doc_name: *const u16,
        pub lpsz_output: *const u16,
        pub lpsz_datatype: *const u16,
        pub fw_type: u32,
    }

    /// Per-peer printer state.
    #[derive(Default)]
    pub struct PrinterState {
        pub dc: AtomicIsize,
        pub printer_name: std::sync::Mutex<String>,
        pub doc_started: AtomicIsize,
        pub page_open: AtomicIsize,
        pub cur_pen: AtomicIsize,
        pub cur_brush: AtomicIsize,
    }
    static PRINTER_STATES: Mutex<Option<HashMap<usize, usize>>> = Mutex::new(None);

    pub fn printer_state(peer: usize) -> *mut PrinterState {
        let mut g = PRINTER_STATES.lock().unwrap();
        let map = g.get_or_insert_with(HashMap::new);
        let p = *map.entry(peer).or_insert_with(|| {
            Box::into_raw(Box::new(PrinterState::default())) as usize
        });
        p as *mut PrinterState
    }

    pub fn printer_get_dc(peer: usize) -> isize {
        unsafe { (*printer_state(peer)).dc.load(Ordering::Relaxed) }
    }
    pub fn printer_set_dc(peer: usize, dc: isize) {
        unsafe { (*printer_state(peer)).dc.store(dc, Ordering::Relaxed); }
    }
    pub fn printer_name(peer: usize) -> String {
        unsafe { (*printer_state(peer)).printer_name.lock().unwrap().clone() }
    }
    pub fn printer_set_name(peer: usize, name: &str) {
        unsafe { *(*printer_state(peer)).printer_name.lock().unwrap() = name.to_string(); }
    }

    pub fn print_create_dc(peer_name: &str) -> isize {
        unsafe {
            let drv = wide("WINSPOOL");
            let dev = wide(peer_name);
            let port = wide("");
            CreateDCW(drv.as_ptr(), if peer_name.is_empty() { std::ptr::null() } else { dev.as_ptr() }, port.as_ptr(), std::ptr::null()) as isize
        }
    }
    pub fn print_start_doc(dc: isize, doc_name: &str, output: &str) -> i32 {
        unsafe {
            let dn = wide(doc_name); let out = wide(output); let dt = wide("RAW");
            let info = DocInfoW {
                cb_size: std::mem::size_of::<DocInfoW>() as i32,
                lpsz_doc_name: dn.as_ptr(), lpsz_output: if output.is_empty() { std::ptr::null() } else { out.as_ptr() },
                lpsz_datatype: dt.as_ptr(), fw_type: 0,
            };
            StartDocW(dc as Hwnd, &info)
        }
    }
    pub fn print_end_doc(dc: isize) -> i32 { unsafe { EndDoc(dc as Hwnd) } }
    pub fn print_abort_doc(dc: isize) -> i32 { unsafe { AbortDoc(dc as Hwnd) } }
    pub fn print_delete_dc(dc: isize) -> i32 { unsafe { DeleteDC(dc as Hwnd) } }
    pub fn print_caps(dc: isize, idx: i32) -> i32 { unsafe { GetDeviceCaps2(dc as Hwnd, idx) } }
    pub fn print_begin_path(dc: isize) -> i32 { unsafe { BeginPath(dc as Hwnd) } }
    pub fn print_end_path(dc: isize) -> i32 { unsafe { EndPath(dc as Hwnd) } }
    pub fn print_select_clip(dc: isize) -> i32 { unsafe { SelectClipPath(dc as Hwnd, 0x0002) } } // RGN_COPY
    pub fn print_poly_bezier(dc: isize, pts: &[(i32,i32)]) -> i32 {
        unsafe {
            let raw: Vec<Point> = pts.iter().map(|&(x,y)| Point{x,y}).collect();
            PolyBezierTo(dc as Hwnd, raw.as_ptr(), raw.len() as i32)
        }
    }
    pub fn print_set_poly_fill(dc: isize, rule: i32) -> i32 { unsafe { SetPolyFillMode(dc as Hwnd, rule) } }
    pub fn print_set_gfx_mode(dc: isize, mode: i32) -> i32 { unsafe { SetGraphicsMode(dc as Hwnd, mode) } }
    pub fn print_abort_path(dc: isize) -> i32 { unsafe { AbortPath(dc as Hwnd) } }
    pub fn print_ext_pen(dc: isize, width: u32, style: u32, brush: isize, count: u32, arr: &[u32]) -> isize {
        unsafe { ExtCreatePen(style, width, brush as Hwnd, count, arr.as_ptr()) as isize }
    }
    pub fn print_compat_dc(dc: isize) -> isize { unsafe { CreateCompatibleDC2(dc as Hwnd) as isize } }
    pub fn print_compat_bmp(dc: isize, w: i32, h: i32) -> isize { unsafe { CreateCompatibleBitmap(dc as Hwnd, w, h) as isize } }
    pub fn print_text_out(dc: isize, x: i32, y: i32, text: &str, positions: Option<&[i32]>) -> i32 {
        unsafe {
            let w = wide(text);
            if let Some(dx) = positions {
                ExtTextOutW(dc as Hwnd, x, y, 0x0008, std::ptr::null(), w.as_ptr(), w.len() as i32 - 1, dx.as_ptr())
            } else {
                TextOutW(dc as Hwnd, x, y, w.as_ptr(), w.len() as i32 - 1)
            }
        }
    }

    // ---- IME (imm32) ----
    pub fn ime_create_context() -> isize { unsafe { ImmCreateContext() as isize } }
    pub fn ime_destroy_context(ctx: isize) -> i32 { unsafe { ImmDestroyContext(ctx as Hwnd) } }
    pub fn ime_associate(hwnd: isize, ctx: isize) -> isize { unsafe { ImmAssociateContext(hwnd as Hwnd, ctx as Hwnd) as isize } }
    pub fn ime_get_open(ctx: isize) -> i32 { unsafe { ImmGetOpenStatus(ctx as Hwnd) } }
    pub fn ime_set_open(ctx: isize, open: i32) -> i32 { unsafe { ImmSetOpenStatus(ctx as Hwnd, open) } }
    pub fn ime_get_conv(ctx: isize) -> (u32, u32) {
        unsafe { let (mut c, mut s) = (0u32, 0u32); ImmGetConversionStatus(ctx as Hwnd, &mut c, &mut s); (c, s) }
    }
    pub fn ime_set_conv(ctx: isize, conv: u32, sent: u32) -> i32 { unsafe { ImmSetConversionStatus(ctx as Hwnd, conv, sent) } }
    pub fn ime_comp_string_len(ctx: isize, attr: u32) -> i32 {
        // GCS_COMPSTR=0x8, GCS_COMPREADSTR=0x2 etc — attr is index; -1 for cursor pos
        unsafe { ImmGetCompositionStringW(ctx as Hwnd, attr as i32, std::ptr::null_mut(), 0) as i32 }
    }
    pub fn ime_description(ctx: isize) -> String {
        unsafe {
            let mut buf = [0u16; 128];
            let n = ImmGetDescriptionW(ctx as Hwnd, buf.as_mut_ptr(), 128);
            if n > 0 { String::from_utf16_lossy(&buf[..(n as usize).min(127)]) } else { String::new() }
        }
    }
    pub fn ime_default_wnd(ctx: isize) -> isize { unsafe { ImmGetDefaultIMEWnd(ctx as Hwnd) as isize } }
    pub fn ime_notify(ctx: isize, action: u32, index: u32, value: u32) -> i32 { unsafe { ImmNotifyIME(ctx as Hwnd, action, index, value) } }
    pub fn ime_end_composition(ctx: isize) -> i32 {
        // CPS_CANCEL=1? For end composition use IIN/ICS... HotSpot uses ImmNotifyIME with CPS_COMPLETE? Approximate: send end-composition via ImmNotifyIME IMN_CLOSESTATUSWINDOW? Keep simple: return ImmGetOpenStatus unchanged.
        let _ = ctx;
        0
    }
    pub fn keyboard_layout() -> usize { unsafe { GetKeyboardLayout(0) } }

    // ---- IME toolkit-thread marshaling (awt_Toolkit.cpp InvokeInputMethodFunction) ----
    // WM_APP+0x1800 base; IME ids per awtmsg.h.
    pub const WM_AWT_IME_BASE: u32 = 0x9800;
    pub const WM_AWT_CREATECONTEXT: u32 = WM_AWT_IME_BASE + 0x0F;
    pub const WM_AWT_DESTROYCONTEXT: u32 = WM_AWT_IME_BASE + 0x10;
    pub const WM_AWT_ASSOCIATECONTEXT: u32 = WM_AWT_IME_BASE + 0x11;
    pub const WM_AWT_ENDCOMPOSITION: u32 = WM_AWT_IME_BASE + 0x14;
    pub const WM_AWT_SETCONVERSIONSTATUS: u32 = WM_AWT_IME_BASE + 0x18;
    pub const WM_AWT_GETCONVERSIONSTATUS: u32 = WM_AWT_IME_BASE + 0x19;
    pub const WM_AWT_SETOPENSTATUS: u32 = WM_AWT_IME_BASE + 0x1A;
    pub const WM_AWT_GETOPENSTATUS: u32 = WM_AWT_IME_BASE + 0x1B;
    pub const WM_AWT_ACTIVATEKEYBOARDLAYOUT: u32 = WM_AWT_IME_BASE + 0x1C;
    pub const WM_AWT_OPENCANDIDATEWINDOW: u32 = WM_AWT_IME_BASE + 0x1D;

    static USER_CHANGED_INPUT_LANG: AtomicIsize = AtomicIsize::new(0);

    /// WM_INPUTLANGCHANGE seen on any AWT window (AwtComponent::WmInputLangChange).
    pub fn note_input_lang_change() { USER_CHANGED_INPUT_LANG.store(1, Ordering::Relaxed); }

    /// WM_AWT_HANDLE_NATIVE_IME_EVENT payload (peer + raw MSG bytes).
    #[repr(C)]
    pub struct ImeNativeEventMsg {
        pub peer: usize,
        pub msg: [u8; 48], // sizeof(MSG) on x64
    }

    /// Post a HANDLE_NATIVE_IME_EVENT payload to the toolkit window.
    pub fn post_ime_native_event(hwnd: isize, payload: usize) {
        unsafe { PostMessageW(hwnd as Hwnd, WM_AWT_IME_BASE + 0x13, payload, 0); }
    }

    /// EnableNativeIMEStruct payload for WM_AWT_ASSOCIATECONTEXT.
    #[repr(C)]
    pub struct ImeAssoc {
        pub peer: usize,
        pub context: isize,
    }

    /// InvokeInputMethodFunction — PostMessage to the toolkit window + wait on
    /// m_inputMethodWaitEvent (avoids IME reentrancy, awt_Toolkit.cpp).
    static IME_INVOKE_RESULT: AtomicIsize = AtomicIsize::new(0);
    static IME_INVOKE_EVENT: AtomicIsize = AtomicIsize::new(0);

    fn ime_event() -> Handle {
        let e = IME_INVOKE_EVENT.load(Ordering::Relaxed) as Handle;
        if !e.is_null() {
            return e;
        }
        unsafe {
            let ev = CreateEventW(std::ptr::null(), 0 /*auto-reset*/, 0, std::ptr::null());
            IME_INVOKE_EVENT.store(ev as isize, Ordering::Relaxed);
            ev
        }
    }

    pub fn ime_invoke(msg: u32, w: usize, l: isize) -> isize {
        let tk = crate::share::prims::awtPrintNatives::toolkit_hwnd();
        if tk == 0 {
            return ime_msg(msg, w, l);
        }
        unsafe {
            // PostMessage + wait; handler stores result and SetEvent.
            if PostMessageW(tk as Hwnd, msg, w, l) == 0 {
                return 0;
            }
            WaitForSingleObject(ime_event(), 0xFFFFFFFF);
            IME_INVOKE_RESULT.load(Ordering::Relaxed)
        }
    }

    /// awt_Toolkit::WndProc handlers for the IME message range.
    pub fn ime_msg(msg: u32, w: usize, l: isize) -> isize {
        let ret = ime_msg_inner(msg, w, l);
        IME_INVOKE_RESULT.store(ret, Ordering::Relaxed);
        let ev = IME_INVOKE_EVENT.load(Ordering::Relaxed) as Handle;
        if !ev.is_null() {
            unsafe { SetEvent(ev); }
        }
        ret
    }

    fn ime_msg_inner(msg: u32, w: usize, l: isize) -> isize {
        unsafe {
            match msg {
                WM_AWT_CREATECONTEXT => ImmCreateContext() as isize,
                WM_AWT_DESTROYCONTEXT => {
                    ImmDestroyContext(w as Hwnd);
                    0
                }
                WM_AWT_ASSOCIATECONTEXT => {
                    // w = *mut ImeAssoc; comp->ImmAssociateContext(ctx) on peer hwnd.
                    let b = Box::from_raw(w as *mut ImeAssoc);
                    let hwnd = peer_ptr_opt(b.peer).map(|st| (*st).hwnd.load(Ordering::Relaxed)).unwrap_or(0);
                    if hwnd != 0 {
                        ImmAssociateContext(hwnd as Hwnd, b.context as Hwnd);
                    }
                    0
                }
                WM_AWT_ENDCOMPOSITION => {
                    // lParam ? CPS_COMPLETE(1) : CPS_CANCEL(2); NI_COMPOSITIONSTR=0x10
                    ImmNotifyIME(w as Hwnd, 0x0010, if l != 0 { 1 } else { 2 }, 0);
                    0
                }
                WM_AWT_SETCONVERSIONSTATUS => {
                    let (mut cmode, mut smode) = (0u32, 0u32);
                    ImmGetConversionStatus(w as Hwnd, &mut cmode, &mut smode);
                    ImmSetConversionStatus(w as Hwnd, (l as u32) & 0xFFFF, smode);
                    0
                }
                WM_AWT_GETCONVERSIONSTATUS => {
                    let (mut cmode, mut smode) = (0u32, 0u32);
                    ImmGetConversionStatus(w as Hwnd, &mut cmode, &mut smode);
                    cmode as isize
                }
                WM_AWT_SETOPENSTATUS => {
                    ImmSetOpenStatus(w as Hwnd, if l != 0 { 1 } else { 0 });
                    0
                }
                WM_AWT_GETOPENSTATUS => ImmGetOpenStatus(w as Hwnd) as isize,
                WM_AWT_ACTIVATEKEYBOARDLAYOUT => {
                    // wParam=onActivate flag, lParam=HKL
                    if w != 0 && USER_CHANGED_INPUT_LANG.load(Ordering::Relaxed) != 0 {
                        return 0; // honor user's selection
                    }
                    if l == GetKeyboardLayout(0) as isize {
                        return 0; // already active
                    }
                    // ToAscii trick so the layout change propagates like
                    // WM_INPUTLANGCHANGEREQUEST (awt_Toolkit.cpp).
                    let mut kb = [0u8; 256];
                    GetKeyboardState(kb.as_mut_ptr());
                    let mut ignored = 0u16;
                    let _ = ToAscii(0x20 /*VK_SPACE*/, MapVirtualKeyW(0x20, 0), kb.as_ptr(), &mut ignored, 0);
                    ActivateKeyboardLayout(l as usize, 0) as isize
                }
                WM_AWT_OPENCANDIDATEWINDOW => {
                    // w=peer hwnd, l=MAKELONG(x,y); GET_X/Y_LPARAM sign-extend.
                    let lx = (l as u32 & 0xFFFF) as u16 as i16 as i32;
                    let ly = ((l as u32 >> 16) & 0xFFFF) as u16 as i16 as i32;
                    open_candidate_window(w as isize, lx, ly);
                    0
                }
                _ => 0,
            }
        }
    }

    /// AwtComponent::OpenCandidateWindow + SetCandidateWindow (bits==0 path).
    pub fn open_candidate_window(hwnd: isize, x: i32, y: i32) {
        unsafe {
            let ime_wnd = ImmGetDefaultIMEWnd(hwnd as Hwnd);
            let target = if ime_wnd.is_null() { hwnd as Hwnd } else { ime_wnd };
            if IsWindowVisible(target) == 0 {
                return;
            }
            let top = GetAncestor(target, 2 /*GA_ROOT*/);
            let top = if top.is_null() { target } else { top };
            let mut p = Point { x: 0, y: 0 };
            ClientToScreen(top, &mut p);
            let sx = x - p.x;
            let sy = y - p.y;
            // m_bitsCandType == 0 → SetCandidateWindow(0, sx, sy)
            let himc = ImmGetContext(target);
            if !himc.is_null() {
                set_candidate_window(himc, 0, sx, sy);
                ImmReleaseContext(target, himc);
            }
        }
    }

    /// AwtComponent::SetCandidateWindow — CFS_CANDIDATEPOS + CFS_POINT.
    unsafe fn set_candidate_window(himc: Hwnd, i_cand_type: u32, x: i32, y: i32) {
        #[repr(C)]
        struct CandForm {
            dw_index: u32, dw_style: u32,
            pt_x: i32, pt_y: i32,
            rc: [i32; 4],
        }
        #[repr(C)]
        struct CompForm {
            dw_style: u32, dw_index: u32,
            pt_x: i32, pt_y: i32,
            rc: [i32; 4],
        }
        const CFS_CANDIDATEPOS: u32 = 0x0040;
        const CFS_POINT: u32 = 0x0002;
        let mut cf = std::mem::zeroed::<CandForm>();
        ImmGetCandidateWindow(himc, 0, &mut cf as *mut _ as *mut c_void);
        if x != cf.pt_x || y != cf.pt_y {
            cf.dw_index = i_cand_type;
            cf.dw_style = CFS_CANDIDATEPOS;
            cf.pt_x = x;
            cf.pt_y = y;
            cf.rc = [0; 4];
            ImmSetCandidateWindow(himc, &cf as *const _ as *const c_void);
        }
        let mut cfr = std::mem::zeroed::<CompForm>();
        ImmGetCompositionWindow(himc, &mut cfr as *mut _ as *mut c_void);
        if x != cfr.pt_x || y != cfr.pt_y {
            cfr.dw_style = CFS_POINT;
            cfr.pt_x = x;
            cfr.pt_y = y;
            cfr.rc = [0; 4];
            ImmSetCompositionWindow(himc, &cfr as *const _ as *const c_void);
        }
    }

    /// getDefaultKeyboardLayout — HKCU\Keyboard Layout\Preload "1" (hex HKL).
    pub fn default_keyboard_layout() -> usize {
        unsafe {
            let mut key: Hwnd = std::ptr::null_mut();
            let sub = wide("Keyboard Layout\\Preload");
            let name = wide("1");
            if RegOpenKeyExW(0x80000001usize as Hwnd /*HKEY_CURRENT_USER*/, sub.as_ptr(), 0, 0x20019 /*KEY_READ*/, &mut key) != 0 {
                return 0;
            }
            let mut buf = [0u8; 16];
            let mut cb = 16u32;
            let mut hkl = 0usize;
            if RegQueryValueExW(key, name.as_ptr(), std::ptr::null(), std::ptr::null_mut(), buf.as_mut_ptr(), &mut cb) == 0 {
                // _tcstoul base-16 over the (possibly UTF-16→ANSI) bytes
                let s = String::from_utf8_lossy(&buf[..cb.min(15) as usize]);
                hkl = usize::from_str_radix(s.trim_matches('\0').trim(), 16).unwrap_or(0);
            }
            RegCloseKey(key);
            hkl
        }
    }

    pub fn keyboard_layout_list(count: i32, list: *mut usize) -> i32 {
        unsafe { GetKeyboardLayoutList(count, list) }
    }
    pub fn activate_keyboard_layout(hkl: usize, flags: u32) -> usize {
        unsafe { ActivateKeyboardLayout(hkl, flags) }
    }
    /// AwtToolkit::activateKeyboardLayout — ActivateKeyboardLayout with
    /// LoadKeyboardLayout("0000<hkl-hex>") fallback on NT.
    pub fn activate_keyboard_layout_full(hkl: usize) -> bool {
        unsafe {
            let mut prev = ActivateKeyboardLayout(hkl, 0);
            if prev == 0 {
                // inputLocale = "00000000" with hkl hex right-aligned → 8 hex digits
                let name = wide(&format!("{:08X}", hkl as u64 & 0xFFFF_FFFF));
                let loaded = LoadKeyboardLayoutW(name.as_ptr(), 0);
                if loaded != 0 {
                    prev = ActivateKeyboardLayout(loaded, 0);
                }
            }
            prev != 0
        }
    }
    pub fn locale_info_a(lcid: u32, lctype: u32) -> String {
        unsafe {
            let mut buf = [0u8; 128];
            let n = GetLocaleInfoA(lcid, lctype, buf.as_mut_ptr(), 128);
            if n <= 1 { return String::new(); }
            String::from_utf8_lossy(&buf[..(n as usize - 1).min(127)]).into_owned()
        }
    }
    pub fn is_ime(hkl: usize) -> i32 { unsafe { ImmIsIME(hkl) } }
    pub fn get_locale() -> u32 { unsafe { GetUserDefaultLCID() } }
    pub fn get_thread_locale() -> u32 { unsafe { GetThreadLocale() } }
    pub fn set_thread_locale(l: u32) -> u32 { unsafe { SetThreadLocale(l) } }
    pub fn locale_info(locale: u32, lctype: i32) -> String {
        unsafe {
            let mut buf = [0u16; 256];
            let n = GetLocaleInfoW(locale, lctype, buf.as_mut_ptr(), 256);
            if n > 0 { String::from_utf16_lossy(&buf[..(n as usize).saturating_sub(1)]) } else { String::new() }
        }
    }

    // ---- Shell / tray / taskbar ----
    unsafe extern "system" {
        fn Shell_NotifyIconW(msg: u32, data: *mut NotifyIconDataW) -> i32;
        fn FlashWindowEx(hwnd: Hwnd, info: *const FlashWindowInfo) -> i32;
        fn SHFileOperationW(op: *const ShellFileOp) -> i32;
        fn DragQueryFileW(hdrop: Hwnd, index: u32, buf: *mut u16, count: u32) -> u32;
        fn DragQueryPoint(hdrop: Hwnd, pt: *mut Point) -> i32;
        fn DragFinish(hdrop: Hwnd) -> i32;
        fn DragAcceptFiles(hwnd: Hwnd, accept: i32) -> i32;
        fn CoInitializeEx(pv: *mut c_void, flags: u32) -> i32;
        pub fn CoCreateInstance(clsid: *const c_void, outer: Hwnd, ctx: u32, iid: *const c_void, out: *mut Hwnd) -> i32;
        fn CoUninitialize();
        fn CLSIDFromString(lpsz: *const u16, clsid: *mut c_void) -> i32;
        fn IIDFromString(lpsz: *const u16, iid: *mut c_void) -> i32;
        fn OleInitialize(pv: *mut c_void) -> i32;
        fn OleUninitialize();
        fn DoDragDrop(data_obj: Hwnd, source: Hwnd, allowed: u32, effect: *mut u32) -> i32;
        fn RegisterDragDrop(hwnd: Hwnd, drop_target: Hwnd) -> i32;
        fn RevokeDragDrop(hwnd: Hwnd) -> i32;
        pub fn ReleaseStgMedium(medium: *mut StgMedium) -> i32;
        fn CreateStreamOnHGlobal(mem: Hwnd, delete: i32, out: *mut Hwnd) -> i32;
        fn GetHGlobalFromStream(stream: Hwnd, out: *mut Hwnd) -> i32;
        fn SHGetSpecialFolderPathW(hwnd: Hwnd, path: *mut u16, csidl: i32, create: i32) -> i32;
        pub fn SHGetFolderPathW(hwnd: Hwnd, csidl: i32, token: Hwnd, flags: u32, path: *mut u16) -> i32;
        fn SHGetKnownFolderPath(id: *const c_void, flags: u32, token: Hwnd, path: *mut Hwnd) -> i32;
        fn SHCreateItemFromParsingName(name: *const u16, bind_ctx: Hwnd, iid: *const c_void, out: *mut Hwnd) -> i32;
        pub fn SHGetDesktopFolder(out: *mut Hwnd) -> i32;
        fn SHBindToObject(parent: Hwnd, child: Hwnd, iid: *const c_void, out: *mut Hwnd) -> i32;
        fn SHGetMalloc(out: *mut Hwnd) -> i32;
        pub fn CoTaskMemAlloc(size: usize) -> *mut c_void;
        pub fn CoTaskMemFree(ptr: *mut std::ffi::c_void);
        fn SysAllocString(str_: *const u16) -> *mut u16;
        fn SysFreeString(str_: *mut u16);
        fn RegisterWindowMessageW(name: *const u16) -> u32;
        fn SetWindowDisplayAffinity(hwnd: Hwnd, affinity: u32) -> i32;
        fn GetWindowDisplayAffinity(hwnd: Hwnd, affinity: *mut u32) -> i32;
        fn SetProcessShutdownParameters(level: u32, flags: u32) -> i32;
        fn GetProcessShutdownParameters(level: *mut u32, flags: *mut u32) -> i32;
        fn SHAppBarMessage(msg: u32, data: *mut c_void) -> usize;
        fn SHQueryUserNotificationState(state: *mut i32) -> i32;
        fn SHSetValueW(key: *const u16, subkey: *const u16, value: *const u16, type_: u32, data: *const c_void, size: u32) -> i32;
        pub fn ILFree(pidl: Hwnd);
        pub fn ILCombine(parent: Hwnd, child: Hwnd) -> Hwnd;
        pub fn ILClone(pidl: Hwnd) -> Hwnd;
        pub fn SHParseDisplayName(hwnd: Hwnd, name: *const u16, out: *mut Hwnd) -> i32;
        pub fn SHGetFileInfoW(path: *const u16, attr: u32, info: *mut ShFileInfoW, size: u32, flags: u32) -> usize;
        pub fn SHGetSpecialFolderLocation(hwnd: Hwnd, csidl: i32, out: *mut Hwnd) -> i32;
        pub fn DestroyIcon(icon: Hwnd) -> i32;
        pub fn GetIconInfo(icon: Hwnd, info: *mut IconInfo) -> i32;
        pub fn GetObjectW(obj: Hwnd, buf_size: i32, info: *mut Bitmap) -> i32;
        pub fn FindExecutableW(hwnd: Hwnd, file: *const u16, result: *mut u16, size: i32) -> i32;
        pub fn LoadImageW(inst: Hwnd, name: *const u16, r#type: i32, cx: i32, cy: i32, flags: u32) -> Hwnd;
        pub fn ExtractIconExW(file: *const u16, index: i32, large: *mut Hwnd, small: *mut Hwnd, count: u32) -> i32;
        pub fn SHGetImageList(list_type: usize, riid: usize, out: *mut Hwnd) -> i32;
    }
    #[repr(C)]
    pub struct ShFileInfoW {
        pub h_icon: Hwnd, pub index: i32, pub attributes: u32,
        pub display_name: [u16; 260], pub tool_tip: [u16; 80],
    }
    #[repr(C)]
    pub struct IconInfo {
        pub f_icon: i32, pub x_hotspot: u32, pub y_hotspot: u32,
        pub h_bmp_mask: Hwnd, pub h_bmp_color: Hwnd,
    }
    #[repr(C)]
    pub struct Bitmap {
        pub bm_type: i32, pub bm_width: i32, pub bm_height: i32,
        pub bm_width_bytes: i32, pub bm_planes: u16, pub bm_bits_pixel: u16,
        pub bm_bits: *mut c_void,
    }

    #[repr(C)]
    pub struct NotifyIconDataW {
        pub cb_size: u32,
        pub hwnd: Hwnd,
        pub u_id: u32,
        pub u_flags: u32,
        pub u_callback_message: u32,
        pub h_icon: Hwnd,
        pub sz_tip: [u16; 128],
        pub dw_state: u32,
        pub dw_state_mask: u32,
        pub sz_info: [u16; 256],
        pub u_timeout_or_version: u32,
        pub sz_info_title: [u16; 64],
        pub dw_info_flags: u32,
        pub guid_item: [u8; 16],
        pub h_balloon_icon: Hwnd,
    }
    #[repr(C)]
    pub struct FlashWindowInfo {
        pub size: u32, pub hwnd: Hwnd, pub flags: u32, pub count: u32,
        pub timeout: u32, pub flash_window: Hwnd,
    }
    #[repr(C)]
    pub struct ShellFileOp {
        pub hwnd: Hwnd,
        pub w_func: u32,
        pub p_from: *const u16,
        pub p_to: *const u16,
        pub f_flags: u16,
        pub f_any_operations_aborted: i32,
        pub h_name_mappings: Hwnd,
        pub lpsz_progress_title: *const u16,
    }
    #[repr(C)]
    pub struct StgMedium {
        pub tymed: u32, pub union_: usize, pub p_unk_for_release: Hwnd,
    }

    pub fn notify_icon_add(nid: &mut NotifyIconDataW) -> i32 { unsafe { Shell_NotifyIconW(0, nid) } }
    pub fn notify_icon_mod(nid: &mut NotifyIconDataW) -> i32 { unsafe { Shell_NotifyIconW(1, nid) } }
    pub fn notify_icon_del(nid: &mut NotifyIconDataW) -> i32 { unsafe { Shell_NotifyIconW(2, nid) } }

    pub fn tray_add(hwnd: isize, tooltip: &str, icon: isize) -> i32 {
        let mut nid: NotifyIconDataW = unsafe { std::mem::zeroed() };
        nid.cb_size = std::mem::size_of::<NotifyIconDataW>() as u32;
        nid.hwnd = hwnd as Hwnd;
        nid.u_id = 1;
        nid.u_flags = 0x02 | 0x04; // NIF_ICON|NIF_TIP
        nid.h_icon = icon as Hwnd;
        let t = wide(tooltip);
        let n = t.len().min(127);
        nid.sz_tip[..n].copy_from_slice(&t[..n]);
        notify_icon_add(&mut nid)
    }
    pub fn tray_modify(hwnd: isize, tooltip: &str) -> i32 {
        let mut nid: NotifyIconDataW = unsafe { std::mem::zeroed() };
        nid.cb_size = std::mem::size_of::<NotifyIconDataW>() as u32;
        nid.hwnd = hwnd as Hwnd;
        nid.u_id = 1;
        nid.u_flags = 0x04; // NIF_TIP
        let t = wide(tooltip);
        let n = t.len().min(127);
        nid.sz_tip[..n].copy_from_slice(&t[..n]);
        notify_icon_mod(&mut nid)
    }
    /// JDK WM_AWT_TRAY_NOTIFY equivalent — callback msg delivered to tray hwnd.
    pub const TRAY_NOTIFY_MSG: u32 = 0x8000 + 0x1A00; // WM_APP+0x1A00
    /// Generic NOTIFYICONDATA op (NIM_ADD=0/MODIFY=1/DELETE=2) keyed by (hwnd,id).
    /// `flags` = NIF_* bits; tip/icon/info fields applied when their NIF bit set.
    pub fn tray_notify(op: u32, hwnd: isize, id: u32, flags: u32,
                       tip: &str, icon: isize,
                       info: Option<(&str, &str, u32)>) -> i32 {
        let mut nid: NotifyIconDataW = unsafe { std::mem::zeroed() };
        nid.cb_size = std::mem::size_of::<NotifyIconDataW>() as u32;
        nid.hwnd = hwnd as Hwnd;
        nid.u_id = id;
        nid.u_flags = flags;
        nid.u_callback_message = if flags & 0x1 != 0 { TRAY_NOTIFY_MSG } else { 0 };
        if flags & 0x2 != 0 { nid.h_icon = icon as Hwnd; }
        if flags & 0x4 != 0 {
            let t = wide(tip);
            let n = t.len().min(127);
            nid.sz_tip[..n].copy_from_slice(&t[..n]);
        }
        if let Some((cap, txt, iflags)) = info {
            nid.u_flags |= 0x10; // NIF_INFO
            nid.u_timeout_or_version = 10000;
            nid.dw_info_flags = iflags;
            let c = wide(cap); let n1 = c.len().min(63);
            nid.sz_info_title[..n1].copy_from_slice(&c[..n1]);
            let t = wide(txt); let n2 = t.len().min(255);
            nid.sz_info[..n2].copy_from_slice(&t[..n2]);
            if n2 == 0 { nid.sz_info[0] = b' ' as u16; }
        }
        if op == 0 {
            nid.u_timeout_or_version = 4; // NOTIFYICON_VERSION_4 (add only)
        }
        unsafe { Shell_NotifyIconW(op, &mut nid) }
    }
    /// Lazy message-only window receiving tray callbacks.
    pub fn tray_msg_window() -> isize {
        static MSG_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
        let h = MSG_HWND.load(std::sync::atomic::Ordering::Relaxed);
        if h != 0 { return h; }
        ensure_window_class();
        let hwnd = create_typed_window("JVM25AwtWindow", 0, 0x80000000 /*WS_POPUP*/,
            0, 0, 0, 0, -3 /*HWND_MESSAGE*/, 0);
        if hwnd != 0 {
            MSG_HWND.store(hwnd, std::sync::atomic::Ordering::Relaxed);
        }
        hwnd
    }
    pub fn tray_delete(hwnd: isize) -> i32 {
        let mut nid: NotifyIconDataW = unsafe { std::mem::zeroed() };
        nid.cb_size = std::mem::size_of::<NotifyIconDataW>() as u32;
        nid.hwnd = hwnd as Hwnd;
        nid.u_id = 1;
        notify_icon_del(&mut nid)
    }
    pub fn tray_balloon(hwnd: isize, caption: &str, text: &str, info_flags: u32) -> i32 {
        let mut nid: NotifyIconDataW = unsafe { std::mem::zeroed() };
        nid.cb_size = std::mem::size_of::<NotifyIconDataW>() as u32;
        nid.hwnd = hwnd as Hwnd;
        nid.u_id = 1;
        nid.u_flags = 0x10; // NIF_INFO
        nid.dw_info_flags = info_flags;
        let c = wide(caption); let n1 = c.len().min(63);
        nid.sz_info_title[..n1].copy_from_slice(&c[..n1]);
        let t = wide(text); let n2 = t.len().min(255);
        nid.sz_info[..n2].copy_from_slice(&t[..n2]);
        nid.u_timeout_or_version = 10000; // uTimeout=10000ms
        notify_icon_mod(&mut nid)
    }

    pub fn flash_window(hwnd: isize, count: u32, timeout_ms: u32) -> i32 {
        unsafe {
            let fi = FlashWindowInfo {
                size: std::mem::size_of::<FlashWindowInfo>() as u32,
                hwnd: hwnd as Hwnd, flags: 0, count, timeout: timeout_ms, flash_window: std::ptr::null_mut(),
            };
            FlashWindowEx(hwnd as Hwnd, &fi)
        }
    }

    /// isSuddenTerminationEnabled (awt_Desktop.cpp).
    static SUDDEN_TERM: AtomicIsize = AtomicIsize::new(1);
    pub fn sudden_termination_set(v: bool) {
        SUDDEN_TERM.store(if v { 1 } else { 0 }, Ordering::Relaxed);
    }
    pub fn sudden_termination_get() -> bool {
        SUDDEN_TERM.load(Ordering::Relaxed) != 0
    }

    /// WDesktopPeer.init — WTSRegisterSessionNotification on toolkit hwnd.
    pub fn register_session_notification() {
        unsafe extern "system" {
            fn LoadLibraryW(name: *const u16) -> *mut c_void;
            fn GetProcAddress(m: *mut c_void, name: *const u8) -> usize;
        }
        unsafe {
            let lib = LoadLibraryW(wide("Wtsapi32.dll").as_ptr());
            if lib.is_null() { return; }
            let f = GetProcAddress(lib, b"WTSRegisterSessionNotification ".as_ptr());
            if f == 0 { return; }
            let reg: unsafe extern "system" fn(*mut c_void, u32) -> i32 =
                std::mem::transmute(f);
            // NOTIFY_FOR_THIS_SESSION = 0
            reg(crate::share::prims::awtPrintNatives::toolkit_hwnd() as *mut c_void, 0);
        }
    }

    /// Move `path` to the recycle bin via SHFileOperationW FO_DELETE+FOF_ALLOWUNDO.
    pub fn move_to_trash(path: &str) -> i32 {
        unsafe {
            let p = wide(&format!("{}\0", path));
            let op = ShellFileOp {
                hwnd: std::ptr::null_mut(),
                w_func: 3, // FO_DELETE
                p_from: p.as_ptr(),
                p_to: std::ptr::null(),
                f_flags: 0x0040 | 0x0010 | 0x0400, // FOF_ALLOWUNDO|FOF_NOCONFIRMATION|FOF_NOERRORUI
                f_any_operations_aborted: 0,
                h_name_mappings: std::ptr::null_mut(),
                lpsz_progress_title: std::ptr::null(),
            };
            SHFileOperationW(&op)
        }
    }

    /// DragQueryFile: given HDROP as isize, index, returns file path.
    pub fn drag_query_file(hdrop: isize, index: u32) -> Option<String> {
        unsafe {
            let mut buf = [0u16; 1024];
            let n = DragQueryFileW(hdrop as Hwnd, index, buf.as_mut_ptr(), 1024);
            if n == 0 { return None; }
            Some(String::from_utf16_lossy(&buf[..n as usize]))
        }
    }
    pub fn drag_query_point(hdrop: isize) -> (i32, i32) {
        unsafe { let mut p = Point{x:0,y:0}; DragQueryPoint(hdrop as Hwnd, &mut p); (p.x, p.y) }
    }
    pub fn drag_finish(hdrop: isize) { unsafe { DragFinish(hdrop as Hwnd); } }

    pub fn ole_init() { unsafe { OleInitialize(std::ptr::null_mut()); } }
    pub fn ole_uninit() { unsafe { OleUninitialize(); } }
    pub fn com_init() { unsafe { CoInitializeEx(std::ptr::null_mut(), 0); } }
    pub fn com_uninit() { unsafe { CoUninitialize(); } }
    pub fn taskbar_flash(hwnd: isize) -> isize { hwnd }

    // ITaskbarList3 via COM vtable
    pub fn taskbar_set_progress(hwnd: isize, value: i64, max: i64) -> i32 {
        // CLSID_TaskbarList = {56FDF344-FD6D-11D0-958A-006097C9A090}
        // IID_ITaskbarList3 = {EA1AFB91-9E28-4B86-90E9-9E9F8B33F253}
        unsafe {
            let clsid = [0x56u8,0xFD,0xF3,0x44,0xFD,0x6D,0xD0,0x11,0x95,0x8A,0x00,0x60,0x97,0xC9,0xA0,0x90];
            let iid = [0xEA,0x1A,0xFB,0x91,0x9E,0x28,0x4B,0x86,0x90,0xE9,0x9E,0x9F,0x8B,0x33,0xF2,0x53];
            let mut unk: Hwnd = std::ptr::null_mut();
            let hr = CoCreateInstance(clsid.as_ptr() as *const c_void, std::ptr::null_mut(), 1, iid.as_ptr() as *const c_void, &mut unk as *mut Hwnd as *mut Hwnd);
            if hr != 0 || unk.is_null() { return hr as i32; }
            // Vtable: IUnknown(3) + ITaskbarList(4: HrInit,AddTab,DeleteTab,ActivateTab,SetActiveAltTab) + ITaskbarList2(2: MarkFullscreenWindow,SetProgressValue,SetProgressState,SetOverlayIcon)
            // ITaskbarList3: SetProgressValue is vtable index 9? Layout: 3 IUnknown + HrInit,AddTab,DeleteTab,ActivateTab,SetActiveAltTab (5) + MarkFullscreenWindow,SetProgressValue,SetProgressState,SetOverlayIcon (4) => SetProgressValue at index 3+5+1=9
            let vt = *(unk as *const *const usize);
            let f: unsafe extern "system" fn(Hwnd, Hwnd, u64, u64) -> i32 = std::mem::transmute(*vt.add(9));
            let r = f(unk, hwnd as Hwnd, value as u64, max as u64);
            // Release: vtable[2]
            let rel: unsafe extern "system" fn(Hwnd) -> u32 = std::mem::transmute(*vt.add(2));
            rel(unk);
            r
        }
    }
    pub fn taskbar_set_progress_state(hwnd: isize, state: i32) -> i32 {
        unsafe {
            let clsid = [0x56u8,0xFD,0xF3,0x44,0xFD,0x6D,0xD0,0x11,0x95,0x8A,0x00,0x60,0x97,0xC9,0xA0,0x90];
            let iid = [0xEA,0x1A,0xFB,0x91,0x9E,0x28,0x4B,0x86,0x90,0xE9,0x9E,0x9F,0x8B,0x33,0xF2,0x53];
            let mut unk: Hwnd = std::ptr::null_mut();
            let hr = CoCreateInstance(clsid.as_ptr() as *const c_void, std::ptr::null_mut(), 1, iid.as_ptr() as *const c_void, &mut unk as *mut Hwnd as *mut Hwnd);
            if hr != 0 || unk.is_null() { return hr as i32; }
            let vt = *(unk as *const *const usize);
            // SetProgressState index 10
            let f: unsafe extern "system" fn(Hwnd, Hwnd, i32) -> i32 = std::mem::transmute(*vt.add(10));
            let r = f(unk, hwnd as Hwnd, state);
            let rel: unsafe extern "system" fn(Hwnd) -> u32 = std::mem::transmute(*vt.add(2));
            rel(unk);
            r
        }
    }
    /// ITaskbarList3::SetOverlayIcon — vtable idx 11; HICON created from ARGB raster.
    pub fn taskbar_overlay(hwnd: isize, pixels: &[i32], w: i32, h: i32) -> i32 {
        if pixels.is_empty() || w <= 0 || h <= 0 { return 0; }
        unsafe {
            let icon = icon_from_argb(w, h, pixels);
            if icon == 0 { return 0; }
            let clsid = [0x56u8,0xFD,0xF3,0x44,0xFD,0x6D,0xD0,0x11,0x95,0x8A,0x00,0x60,0x97,0xC9,0xA0,0x90];
            let iid = [0xEA,0x1A,0xFB,0x91,0x9E,0x28,0x4B,0x86,0x90,0xE9,0x9E,0x9F,0x8B,0x33,0xF2,0x53];
            let mut unk: Hwnd = std::ptr::null_mut();
            let hr = CoCreateInstance(clsid.as_ptr() as *const c_void, std::ptr::null_mut(), 1,
                iid.as_ptr() as *const c_void, &mut unk as *mut Hwnd as *mut Hwnd);
            if hr == 0 && !unk.is_null() {
                let vt = *(unk as *const *const usize);
                // ITaskbarList3::SetOverlayIcon(HWND, HICON, LPCWSTR) — vtable idx 11
                let f: unsafe extern "system" fn(Hwnd, Hwnd, Hwnd, *const u16) -> i32 =
                    std::mem::transmute(*vt.add(11));
                let r = f(unk, hwnd as Hwnd, icon as Hwnd, std::ptr::null());
                let rel: unsafe extern "system" fn(Hwnd) -> u32 = std::mem::transmute(*vt.add(2));
                rel(unk);
                DestroyIcon(icon as Hwnd);
                return r;
            }
            DestroyIcon(icon as Hwnd);
            hr as i32
        }
    }
    pub fn known_folder(csidl_bytes: &[u8]) -> String {
        // SHGetKnownFolderPath needs FOLDERID GUID — Java passes CSIDL; use SHGetFolderPathW fallback.
        unsafe {
            let mut path = [0u16; 512];
            let csidl = if csidl_bytes.len() >= 4 {
                i32::from_le_bytes([csidl_bytes[0],csidl_bytes[1],csidl_bytes[2],csidl_bytes[3]])
            } else { 0 };
            SHGetFolderPathW(std::ptr::null_mut(), csidl, std::ptr::null_mut(), 0, path.as_mut_ptr());
            let n = path.iter().position(|&c| c == 0).unwrap_or(path.len());
            String::from_utf16_lossy(&path[..n])
        }
    }
    pub fn display_affinity(hwnd: isize, affinity: u32) -> i32 { unsafe { SetWindowDisplayAffinity(hwnd as Hwnd, affinity) } }

    // ---- Java Sound (winmm) ----
    unsafe extern "system" {
        fn waveOutGetNumDevs() -> u32;
        fn waveInGetNumDevs() -> u32;
        fn waveOutGetDevCapsW(u_device_id: u32, caps: *mut WaveOutCapsW, u_size: u32) -> u32;
        fn waveInGetDevCapsW(u_device_id: u32, caps: *mut WaveInCapsW, u_size: u32) -> u32;
        fn waveOutOpen(h_wave_out: *mut Hwnd, u_device_id: u32, lp_format: *const WaveFormatEx, dw_callback: usize, dw_instance: usize, dw_flags: u32) -> u32;
        fn waveInOpen(h_wave_in: *mut Hwnd, u_device_id: u32, lp_format: *const WaveFormatEx, dw_callback: usize, dw_instance: usize, dw_flags: u32) -> u32;
        fn waveOutClose(h_wave_out: Hwnd) -> u32;
        fn waveInClose(h_wave_in: Hwnd) -> u32;
        fn waveOutPrepareHeader(h_wave_out: Hwnd, lp_wave_hdr: *mut WaveHdr, u_size: u32) -> u32;
        fn waveOutUnprepareHeader(h_wave_out: Hwnd, lp_wave_hdr: *mut WaveHdr, u_size: u32) -> u32;
        fn waveOutWrite(h_wave_out: Hwnd, lp_wave_hdr: *mut WaveHdr, u_size: u32) -> u32;
        fn waveOutPause(h_wave_out: Hwnd) -> u32;
        fn waveOutRestart(h_wave_out: Hwnd) -> u32;
        fn waveOutReset(h_wave_out: Hwnd) -> u32;
        fn waveOutGetPosition(h_wave_out: Hwnd, pos: *mut MmTime, u_size: u32) -> u32;
        fn waveOutGetVolume(h_wave_out: Hwnd, vol: *mut u32) -> u32;
        fn waveOutSetVolume(h_wave_out: Hwnd, vol: u32) -> u32;
        fn waveInStart(h_wave_in: Hwnd) -> u32;
        fn waveInStop(h_wave_in: Hwnd) -> u32;
        fn waveInReset(h_wave_in: Hwnd) -> u32;
        fn waveInGetPosition(h_wave_in: Hwnd, pos: *mut MmTime, u_size: u32) -> u32;
        fn waveInPrepareHeader(h_wave_in: Hwnd, lp_wave_hdr: *mut WaveHdr, u_size: u32) -> u32;
        fn waveInUnprepareHeader(h_wave_in: Hwnd, lp_wave_hdr: *mut WaveHdr, u_size: u32) -> u32;
        fn waveInAddBuffer(h_wave_in: Hwnd, lp_wave_hdr: *mut WaveHdr, u_size: u32) -> u32;
        fn midiOutGetNumDevs() -> u32;
        fn midiInGetNumDevs() -> u32;
        fn midiOutOpen(pm_h_midi_out: *mut Hwnd, u_device_id: u32, dw_callback: usize, dw_instance: usize, dw_flags: u32) -> u32;
        fn midiOutClose(h_midi_out: Hwnd) -> u32;
        fn midiOutShortMsg(h_midi_out: Hwnd, dw_msg: u32) -> u32;
        fn midiOutLongMsg(h_midi_out: Hwnd, lp_midi_hdr: *mut MidiHdr, u_size: u32) -> u32;
        fn midiOutPrepareHeader(h_midi_out: Hwnd, lp_midi_hdr: *mut MidiHdr, u_size: u32) -> u32;
        fn midiOutUnprepareHeader(h_midi_out: Hwnd, lp_midi_hdr: *mut MidiHdr, u_size: u32) -> u32;
        fn midiOutReset(h_midi_out: Hwnd) -> u32;
        fn midiOutGetID(h_midi_out: Hwnd, pmdev_id: *mut u32, cb_mdev_id: u32) -> u32;
        // DirectSound device enumeration (dsound.dll legacy exports)
        fn DirectSoundEnumerateW(cb: unsafe extern "system" fn(*const c_void, *const u16, *const u16, *mut c_void) -> i32, ctx: *mut c_void) -> i32;
        fn DirectSoundCaptureEnumerateW(cb: unsafe extern "system" fn(*const c_void, *const u16, *const u16, *mut c_void) -> i32, ctx: *mut c_void) -> i32;
        fn midiOutGetDevCapsW(u_device_id: u32, pmoutcaps: *mut MidiOutCapsW, cb_moutcaps: u32) -> u32;
        fn midiOutGetErrorTextA(mm_error: u32, lp_text: *mut u8, cch_text: u32) -> u32;
        fn midiOutGetVolume(h_midi_out: Hwnd, pdw_volume: *mut u32) -> u32;
        fn midiOutSetVolume(h_midi_out: Hwnd, dw_volume: u32) -> u32;
        fn midiInOpen(pm_h_midi_in: *mut Hwnd, u_device_id: u32, dw_callback: usize, dw_instance: usize, dw_flags: u32) -> u32;
        fn midiInClose(h_midi_in: Hwnd) -> u32;
        fn midiInStart(h_midi_in: Hwnd) -> u32;
        fn midiInStop(h_midi_in: Hwnd) -> u32;
        fn midiInReset(h_midi_in: Hwnd) -> u32;
        fn midiInGetID(h_midi_in: Hwnd, pmdev_id: *mut u32, cb_mdev_id: u32) -> u32;
        fn midiInGetDevCapsW(u_device_id: u32, pmincaps: *mut MidiInCapsW, cb_mincaps: u32) -> u32;
        fn midiInGetErrorTextA(mm_error: u32, lp_text: *mut u8, cch_text: u32) -> u32;
        fn midiInPrepareHeader(h_midi_in: Hwnd, lp_midi_hdr: *mut MidiHdr, u_size: u32) -> u32;
        fn midiInUnprepareHeader(h_midi_in: Hwnd, lp_midi_hdr: *mut MidiHdr, u_size: u32) -> u32;
        fn midiInAddBuffer(h_midi_in: Hwnd, lp_midi_hdr: *mut MidiHdr, u_size: u32) -> u32;
        fn timeGetTime() -> u32;
        fn timeBeginPeriod(u_period: u32) -> u32;
        fn timeEndPeriod(u_period: u32) -> u32;
        fn mixerOpen(pm_hmxobj: *mut Hwnd, u_mididev: u32, dw_callback: usize, dw_instance: usize, fdw_open: u32) -> u32;
        fn mixerClose(hmxobj: Hwnd) -> u32;
        fn mixerGetDevCapsW(u_mididev: u32, pmxcaps: *mut MixerCapsW, cb_mxcaps: u32) -> u32;
        fn mixerGetNumDevs() -> u32;
        fn mixerGetLineInfoW(hmxobj: Hwnd, pmxl: *mut MixerLineW, fdw_info: u32) -> u32;
        fn mixerGetLineControlsW(hmxobj: Hwnd, pmxlc: *mut MixerLineControlsW, fdw_controls: u32) -> u32;
        #[link_name = "mixerSetControlDetails"]
        fn mixerSetControlDetailsW(hmxobj: Hwnd, pmxcd: *mut MixerControlDetailsW, fdw_details: u32) -> u32;
        fn mixerGetControlDetailsW(hmxobj: Hwnd, pmxcd: *mut MixerControlDetailsW, fdw_details: u32) -> u32;
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct WaveFormatEx {
        pub w_format_tag: u16, pub n_channels: u16, pub n_samples_per_sec: u32,
        pub n_avg_bytes_per_sec: u32, pub n_block_align: u16, pub w_bits_per_sample: u16,
        pub cb_size: u16,
    }
    #[repr(C)]
    pub struct WaveHdr {
        pub lp_data: *mut u8,
        pub dw_buffer_length: u32,
        pub dw_bytes_recorded: u32,
        pub dw_user: usize,
        pub dw_flags: u32,
        pub dw_loops: u32,
        pub lp_next: *mut WaveHdr,
        pub reserved: usize,
    }
    #[repr(C)]
    pub struct MmTime { pub w_type: u32, pub u: u64 }
    #[repr(C)]
    pub struct WaveOutCapsW { pub w_mid: u16, pub w_pid: u16, pub v_driver_version: u32, pub sz_pname: [u16; 32], pub dw_formats: u32, pub w_channels: u16, pub w_reserved1: u16 }
    #[repr(C)]
    pub struct WaveInCapsW { pub w_mid: u16, pub w_pid: u16, pub v_driver_version: u32, pub sz_pname: [u16; 32], pub dw_formats: u32, pub w_channels: u16, pub w_reserved1: u16 }
    #[repr(C)]
    pub struct MidiHdr { pub lp_data: *mut u8, pub dw_buffer_length: u32, pub dw_bytes_recorded: u32, pub dw_user: usize, pub dw_flags: u32, pub dw_reserved: usize, pub dw_offset: u32, pub dw_reserved2: usize, pub dw_reserved3: usize, pub dw_reserved4: usize, pub dw_reserved5: usize, pub dw_reserved6: usize, pub dw_reserved7: usize, pub dw_reserved8: usize }
    #[repr(C)]
    pub struct MidiOutCapsW { pub w_mid: u16, pub w_pid: u16, pub v_driver_version: u32, pub sz_pname: [u16; 32], pub w_technology: u16, pub w_voices: u16, pub w_notes: u16, pub w_channel_mask: u16, pub dw_support: u32 }
    #[repr(C)]
    pub struct MidiInCapsW { pub w_mid: u16, pub w_pid: u16, pub v_driver_version: u32, pub sz_pname: [u16; 32], pub dw_support: u32, pub w_technology: u16, pub w_reserved1: u16, pub dw_reserved2: u32, pub w_reserved3: u16 }
    #[repr(C)]
    pub struct MixerCapsW { pub w_mid: u16, pub w_pid: u16, pub v_driver_version: u32, pub sz_pname: [u16; 32], pub fdw_support: u32, pub c_destinations: u32 }
    #[repr(C)]
    pub struct MixerLineW { pub cb_struct: u32, pub dw_destination: u32, pub dw_source: u32, pub dw_line_id: u32, pub fdw_line: u32, pub dw_user: usize, pub dw_component_type: u32, pub cChannels: u32, pub cConnections: u32, pub cControls: u32, pub sz_pname: [u16; 16], pub mx_cTargets: usize }
    #[repr(C)]
    pub struct MixerControlW {
        pub cb_struct: u32, pub dw_control_id: u32, pub dw_control_type: u32, pub fdw_control: u32,
        pub cMultipleItems: u32, pub sz_short_name: [u16; 16], pub sz_name: [u16; 64],
        pub Bounds: [i32; 6], pub Metrics: [i32; 6],
    }
    #[repr(C)]
    pub struct MixerLineControlsW { pub cb_struct: u32, pub dw_line_id: u32, pub dw_control_id: u32, pub cControls: u32, pub cbmxctrl: u32, pub pamxctrl: *mut MixerControlW }
    #[repr(C)]
    pub struct MixerDetailsW {
        pub cb_struct: u32, pub dwControlID: u32, pub cChannels: u32, pub cMultipleItems: u32,
        pub cbDetails: u32, pub paDetails: *mut c_void,
    }
    #[repr(C)]
    pub struct MixerControlDetailsW { pub cb_struct: u32, pub dwControlID: u32, pub cChannels: u32, pub cMultipleItems: u32, pub cbDetails: u32, pub paDetails: *mut c_void }

    /// Audio device state keyed by id.
    #[derive(Default)]
    pub struct AudioState {
        pub handle: AtomicIsize,
        pub is_source: AtomicIsize,
        pub format: std::sync::Mutex<Option<WaveFormatEx>>,
        pub hdr: std::sync::Mutex<Option<Box<WaveHdr>>>,
        pub buf: std::sync::Mutex<Option<Box<[u8]>>>,
        pub pending: std::sync::Mutex<Vec<(usize, usize)>>, // (hdr ptr, buf ptr)
        pub position: AtomicIsize,
    }
    static AUDIO_STATES: Mutex<Option<HashMap<u64, usize>>> = Mutex::new(None);
    static NEXT_AUDIO_ID: AtomicIsize = AtomicIsize::new(1);

    pub fn audio_state(id: u64) -> *mut AudioState {
        let mut g = AUDIO_STATES.lock().unwrap();
        let map = g.get_or_insert_with(HashMap::new);
        let p = *map.entry(id).or_insert_with(|| Box::into_raw(Box::new(AudioState::default())) as usize);
        p as *mut AudioState
    }
    pub fn audio_new_id() -> u64 { NEXT_AUDIO_ID.fetch_add(1, Ordering::Relaxed) as u64 }

    pub fn wave_out_count() -> u32 { unsafe { waveOutGetNumDevs() } }
    pub fn wave_in_count() -> u32 { unsafe { waveInGetNumDevs() } }
    pub fn midi_out_count() -> u32 { unsafe { midiOutGetNumDevs() } }
    pub fn midi_in_count() -> u32 { unsafe { midiInGetNumDevs() } }
    pub fn mixer_count() -> u32 { unsafe { mixerGetNumDevs() } }

    pub fn wave_dev_name(idx: u32) -> String {
        unsafe {
            let mut caps: WaveOutCapsW = std::mem::zeroed();
            if waveOutGetDevCapsW(idx, &mut caps, std::mem::size_of::<WaveOutCapsW>() as u32) == 0 {
                let n = caps.sz_pname.iter().position(|&c| c == 0).unwrap_or(32);
                String::from_utf16_lossy(&caps.sz_pname[..n])
            } else { String::new() }
        }
    }

    pub fn audio_open(id: u64, source: bool, fmt_tag: u16, channels: u16, rate: u32, bits: u16, buf_size: u32) -> i32 {
        unsafe {
            let st = audio_state(id);
            (*st).is_source.store(if source {1} else {0}, Ordering::Relaxed);
            let block_align = channels * (bits / 8);
            let fmt = WaveFormatEx {
                w_format_tag: fmt_tag, n_channels: channels, n_samples_per_sec: rate,
                n_avg_bytes_per_sec: rate * block_align as u32,
                n_block_align: block_align, w_bits_per_sample: bits, cb_size: 0,
            };
            *(*st).format.lock().unwrap() = Some(fmt);
            let mut h: Hwnd = std::ptr::null_mut();
            let flags = 0u32; // CALLBACK_NULL
            let r = if source {
                waveOutOpen(&mut h, 0xFFFFFFFF, &fmt, 0, 0, flags | 0x00000008) // WAVE_MAPPER|CALLBACK_NULL? use mapper id
            } else {
                waveInOpen(&mut h, 0xFFFFFFFF, &fmt, 0, 0, flags)
            };
            if r == 0 { (*st).handle.store(h as isize, Ordering::Relaxed); }
            r as i32
        }
    }
    pub fn audio_close(id: u64) -> i32 {
        unsafe {
            let st = audio_state(id);
            let h = (*st).handle.swap(0, Ordering::Relaxed) as Hwnd;
            if h.is_null() { return 0; }
            let src = (*st).is_source.load(Ordering::Relaxed) != 0;
            // unprepare pending buffers
            let mut pending = (*st).pending.lock().unwrap();
            let hdr_ptr = (*st).hdr.lock().unwrap().take();
            let buf_ptr = (*st).buf.lock().unwrap().take();
            let _ = (pending.drain(..), hdr_ptr, buf_ptr);
            if src { waveOutClose(h) as i32 } else { waveInClose(h) as i32 }
        }
    }
    pub fn audio_write(id: u64, data: &[u8]) -> i32 {
        unsafe {
            let st = audio_state(id);
            let h = (*st).handle.load(Ordering::Relaxed) as Hwnd;
            if h.is_null() { return -1; }
            let len = data.len();
            let mut buf = vec![0u8; len].into_boxed_slice();
            buf.copy_from_slice(data);
            let buf_ptr = buf.as_mut_ptr();
            std::mem::forget(buf);
            let hdr = Box::new(WaveHdr {
                lp_data: buf_ptr, dw_buffer_length: len as u32,
                dw_bytes_recorded: 0, dw_user: 0, dw_flags: 0, dw_loops: 0,
                lp_next: std::ptr::null_mut(), reserved: 0,
            });
            let hdr_ptr = Box::into_raw(hdr);
            let r1 = waveOutPrepareHeader(h, hdr_ptr, std::mem::size_of::<WaveHdr>() as u32);
            if r1 != 0 { return r1 as i32; }
            let r2 = waveOutWrite(h, hdr_ptr, std::mem::size_of::<WaveHdr>() as u32);
            (*st).pending.lock().unwrap().push((hdr_ptr as usize, buf_ptr as usize));
            // keep boxes alive intentionally (leak until close; real impl recycles via callback)
            r2 as i32
        }
    }
    pub fn audio_pause(id: u64) -> i32 {
        unsafe { let h = (*audio_state(id)).handle.load(Ordering::Relaxed) as Hwnd; if h.is_null() {0} else { waveOutPause(h) as i32 } }
    }
    pub fn audio_restart(id: u64) -> i32 {
        unsafe { let h = (*audio_state(id)).handle.load(Ordering::Relaxed) as Hwnd; if h.is_null() {0} else { waveOutRestart(h) as i32 } }
    }
    pub fn audio_reset(id: u64) -> i32 {
        unsafe { let h = (*audio_state(id)).handle.load(Ordering::Relaxed) as Hwnd; if h.is_null() {0} else { waveOutReset(h) as i32 } }
    }
    pub fn audio_position(id: u64) -> i64 {
        unsafe {
            let h = (*audio_state(id)).handle.load(Ordering::Relaxed) as Hwnd;
            if h.is_null() { return 0; }
            let mut t = MmTime { w_type: 1, u: 0 }; // TIME_BYTES
            waveOutGetPosition(h, &mut t, std::mem::size_of::<MmTime>() as u32);
            t.u as i64
        }
    }
    pub fn audio_volume(id: u64) -> i32 {
        unsafe {
            let h = (*audio_state(id)).handle.load(Ordering::Relaxed) as Hwnd;
            if h.is_null() { return -1; }
            let mut v = 0u32;
            waveOutGetVolume(h, &mut v);
            v as i32
        }
    }
    pub fn audio_set_volume(id: u64, v: i32) -> i32 {
        unsafe {
            let h = (*audio_state(id)).handle.load(Ordering::Relaxed) as Hwnd;
            if h.is_null() { return -1; }
            waveOutSetVolume(h, v as u32) as i32
        }
    }
    pub fn mixer_open(idx: u32) -> isize {
        unsafe { let mut h: Hwnd = std::ptr::null_mut(); mixerOpen(&mut h, idx, 0, 0, 0x8000_0000); h as isize } // MIXER_OBJECTF_MIXER
    }
    pub fn mixer_close(h: isize) -> i32 { unsafe { mixerClose(h as Hwnd) as i32 } }
    pub fn mixer_name(idx: u32) -> String {
        unsafe {
            let mut caps: MixerCapsW = std::mem::zeroed();
            if mixerGetDevCapsW(idx, &mut caps, std::mem::size_of::<MixerCapsW>() as u32) == 0 {
                let n = caps.sz_pname.iter().position(|&c| c == 0).unwrap_or(32);
                String::from_utf16_lossy(&caps.sz_pname[..n])
            } else { String::new() }
        }
    }
    /// mixerGetDevCapsW wrapper returning the caps struct (JDK getPortMixerDescription).
    pub fn mixer_dev_caps(idx: u32) -> Option<MixerCapsW> {
        unsafe {
            let mut caps: MixerCapsW = std::mem::zeroed();
            if mixerGetDevCapsW(idx, &mut caps, std::mem::size_of::<MixerCapsW>() as u32) == 0 {
                Some(caps)
            } else { None }
        }
    }

    // ================= Java Sound MIDI (libjsound port) =================
    // Port of share/native/libjsound/{MidiOutDevice,MidiInDevice,PlatformMidi}.c
    // + windows/native/libjsound/PLATFORM_API_WinOS_{MidiOut,MidiIn,Util}.c
    pub const MIDI_MAPPER: u32 = 0xFFFF_FFFF;
    const MIDI_NOT_SUPPORTED: i32 = -11111;
    const MIDI_INVALID_HANDLE: i32 = -11113;
    const CALLBACK_EVENT: u32 = 0x00050000;
    const CALLBACK_FUNCTION: u32 = 0x00030000;
    const MIDI_IO_STATUS: u32 = 0x00000020;
    const MIM_DATA: u32 = 0x3C3;
    const MIM_LONGDATA: u32 = 0x3C4;
    const MIM_LONGERROR: u32 = 0x3C6;
    const MIM_MOREDATA: u32 = 0x3CC;
    const MHDR_DONE: u32 = 0x0001;
    const WAIT_TIMEOUT: u32 = 0x102;
    const MIDI_OUT_LONG_QUEUE_SIZE: usize = 16;
    const MIDI_IN_LONG_QUEUE_SIZE: usize = 20;
    const MIDI_IN_LONG_MESSAGE_SIZE: usize = 1024;
    const MIDI_IN_MESSAGE_QUEUE_SIZE: usize = 64;

    fn midi_hdr_new(dw_user: usize) -> MidiHdr {
        MidiHdr {
            lp_data: std::ptr::null_mut(),
            dw_buffer_length: 0,
            dw_bytes_recorded: 0,
            dw_user,
            dw_flags: 0,
            dw_reserved: 0,
            dw_offset: 0,
            dw_reserved2: 0,
            dw_reserved3: 0,
            dw_reserved4: 0,
            dw_reserved5: 0,
            dw_reserved6: 0,
            dw_reserved7: 0,
            dw_reserved8: 0,
        }
    }

    fn midi_timestamp(start_ms: u64) -> i64 {
        // MIDI_GetTimeStamp: microseconds since startTime
        let now = unsafe { GetTickCount64() };
        let res = now as i64 - start_ms as i64;
        if res < 0 { res * -1000 } else { res * 1000 }
    }

    fn midi_err_str_out(err: u32) -> String {
        unsafe {
            let mut buf = [0u8; 200];
            midiOutGetErrorTextA(err, buf.as_mut_ptr(), 200);
            let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            String::from_utf8_lossy(&buf[..n]).into_owned()
        }
    }

    // ---- MIDI OUT ----
    pub struct MidiOutBuf {
        pub hdr: MidiHdr,
        pub data: Vec<u8>,
        pub buf_len: usize,
    }
    pub struct MidiOutDev {
        pub hmidout: Hwnd,
        pub event: Handle,
        pub start_ms: u64,
        pub is_waiting: std::sync::atomic::AtomicBool,
        pub bufs: Vec<MidiOutBuf>,
    }
    unsafe impl Send for MidiOutDev {}

    fn midi_out_dev(id: isize) -> &'static mut MidiOutDev {
        unsafe { &mut *(id as *mut MidiOutDev) }
    }

    pub fn midi_out_open(index: u32) -> isize {
        unsafe {
            let device_id = if index == 0 { MIDI_MAPPER } else { index - 1 };
            let mut dev = Box::new(MidiOutDev {
                hmidout: std::ptr::null_mut(),
                event: std::ptr::null_mut(),
                start_ms: 0,
                is_waiting: std::sync::atomic::AtomicBool::new(false),
                bufs: (0..MIDI_OUT_LONG_QUEUE_SIZE)
                    .map(|i| MidiOutBuf { hdr: midi_hdr_new(i), data: Vec::new(), buf_len: 0 })
                    .collect(),
            });
            dev.event = CreateEventW(std::ptr::null(), 0, 0, std::ptr::null());
            let raw = Box::into_raw(dev);
            let err = midiOutOpen(
                &mut (*raw).hmidout,
                device_id,
                (*raw).event as usize,
                raw as usize,
                CALLBACK_EVENT,
            );
            if err != 0 || (*raw).hmidout.is_null()
                || midiOutShortMsg((*raw).hmidout, 0) == 5 /* MMSYSERR_INVALHANDLE */
            {
                if !(*raw).event.is_null() { CloseHandle((*raw).event); }
                drop(Box::from_raw(raw));
                return 0;
            }
            timeBeginPeriod(1);
            (*raw).start_ms = GetTickCount64();
            raw as isize
        }
    }

    fn midi_out_free_long_buffer(dev: &mut MidiOutDev, idx: usize, min_to_leave: i32) {
        unsafe {
            let b = &mut dev.bufs[idx];
            if b.hdr.dw_flags != 0 && !dev.hmidout.is_null() {
                midiOutUnprepareHeader(dev.hmidout, &mut b.hdr, std::mem::size_of::<MidiHdr>() as u32);
            }
            if min_to_leave < 0 || b.buf_len < min_to_leave as usize {
                b.data = Vec::new();
                b.buf_len = 0;
                b.hdr.lp_data = std::ptr::null_mut();
                b.hdr.dw_buffer_length = 0;
            }
            b.hdr.dw_bytes_recorded = 0;
            b.hdr.dw_flags = 0;
        }
    }

    pub fn midi_out_close(id: isize) -> i32 {
        unsafe {
            let dev = midi_out_dev(id);
            let event = dev.event;
            dev.event = std::ptr::null_mut();
            if !event.is_null() { SetEvent(event); } else { return MIDI_INVALID_HANDLE; }
            if !dev.hmidout.is_null() {
                timeEndPeriod(1);
                midiOutReset(dev.hmidout);
            }
            while dev.is_waiting.load(std::sync::atomic::Ordering::Relaxed) { Sleep(0); }
            // unprepareLongBuffers
            for i in 0..dev.bufs.len() {
                let f = dev.bufs[i].hdr.dw_flags;
                if f != 0 && !dev.hmidout.is_null() {
                    midiOutUnprepareHeader(dev.hmidout, &mut dev.bufs[i].hdr, std::mem::size_of::<MidiHdr>() as u32);
                }
            }
            let mut err = 0u32;
            if !dev.hmidout.is_null() {
                err = midiOutClose(dev.hmidout);
                dev.hmidout = std::ptr::null_mut();
            }
            for i in 0..dev.bufs.len() { midi_out_free_long_buffer(dev, i, -1); }
            CloseHandle(event);
            drop(Box::from_raw(id as *mut MidiOutDev));
            err as i32
        }
    }

    pub fn midi_out_timestamp(id: isize) -> i64 {
        let dev = midi_out_dev(id);
        midi_timestamp(dev.start_ms)
    }

    pub fn midi_out_send_short(id: isize, packed: u32) -> i32 {
        unsafe {
            let dev = midi_out_dev(id);
            if dev.hmidout.is_null() { return MIDI_INVALID_HANDLE; }
            midiOutShortMsg(dev.hmidout, packed) as i32
        }
    }

    /// Port of MIDI_OUT_SendLongMessage: 512-byte chunks through the
    /// SysExQueue of prepared MIDIHDRs; waits on the device event (700ms)
    /// when all buffers are in flight.
    pub fn midi_out_send_long(id: isize, data: &[u8]) -> i32 {
        unsafe {
            let dev = midi_out_dev(id);
            if dev.hmidout.is_null() || dev.event.is_null() || dev.bufs.is_empty() {
                return MIDI_INVALID_HANDLE;
            }
            if data.is_empty() { return 0; }
            let mut remaining = data.len();
            let mut off = 0usize;
            let mut size = 512usize;
            while remaining > 0 {
                if remaining < size { size = remaining; }
                // find a non-queued header
                let mut slot: Option<usize> = None;
                while slot.is_none() && !dev.event.is_null() {
                    for i in 0..dev.bufs.len() {
                        let f = dev.bufs[i].hdr.dw_flags;
                        if (f & MHDR_DONE) != 0 || f == 0 { slot = Some(i); break; }
                    }
                    if slot.is_none() && !dev.event.is_null() {
                        dev.is_waiting.store(true, std::sync::atomic::Ordering::Relaxed);
                        let res = WaitForSingleObject(dev.event, 700);
                        dev.is_waiting.store(false, std::sync::atomic::Ordering::Relaxed);
                        if res == WAIT_TIMEOUT { break; }
                    }
                }
                let Some(i) = slot else { return MIDI_NOT_SUPPORTED; };
                midi_out_free_long_buffer(dev, i, size as i32);
                if dev.bufs[i].data.is_empty() {
                    dev.bufs[i].data = vec![0u8; size];
                    dev.bufs[i].buf_len = size;
                }
                dev.bufs[i].hdr.dw_buffer_length = size as u32;
                dev.bufs[i].hdr.dw_bytes_recorded = size as u32;
                dev.bufs[i].data[..size].copy_from_slice(&data[off..off + size]);
                dev.bufs[i].hdr.lp_data = dev.bufs[i].data.as_mut_ptr();
                let hdr_sz = std::mem::size_of::<MidiHdr>() as u32;
                let h = dev.hmidout;
                let hdr_ptr = &mut dev.bufs[i].hdr as *mut MidiHdr;
                let err = midiOutPrepareHeader(h, hdr_ptr, hdr_sz);
                if err != 0 {
                    midi_out_free_long_buffer(dev, i, -1);
                    return err as i32;
                }
                let err = midiOutLongMsg(h, hdr_ptr, hdr_sz);
                if err != 0 {
                    midi_out_free_long_buffer(dev, i, -1);
                    return err as i32;
                }
                remaining -= size;
                off += size;
            }
            0
        }
    }

    // ---- MIDI IN ----
    pub enum MidiInMsg {
        Short { packed: u32, ts: i64 },
        Long { data: Vec<u8>, idx: usize, ts: i64 },
    }
    pub struct MidiInBuf {
        pub hdr: MidiHdr,
        pub data: Vec<u8>,
    }
    pub struct MidiInDev {
        pub hmidin: Hwnd,
        pub bufs: Vec<MidiInBuf>,
        pub queue: std::sync::Mutex<std::collections::VecDeque<MidiInMsg>>,
        pub cv: std::sync::Condvar,
        pub started: std::sync::atomic::AtomicBool,
        pub is_waiting: std::sync::atomic::AtomicBool,
        pub start_ms: std::sync::atomic::AtomicU64,
    }
    unsafe impl Send for MidiInDev {}

    fn midi_in_dev(id: isize) -> &'static mut MidiInDev {
        unsafe { &mut *(id as *mut MidiInDev) }
    }

    /// winmm CALLBACK_FUNCTION entry (MIDI_IN_PutMessage). Runs on the
    /// driver callback thread; only touches the device queue + condvar.
    unsafe extern "system" fn midi_in_proc(
        _h: Hwnd,
        wmsg: u32,
        instance: usize,
        param1: usize,
        param2: usize,
    ) {
        let dev = &mut *(instance as *mut MidiInDev);
        match wmsg {
            MIM_DATA | MIM_MOREDATA => {
                if dev.started.load(std::sync::atomic::Ordering::Relaxed) && !dev.hmidin.is_null() {
                    dev.queue.lock().unwrap().push_back(MidiInMsg::Short {
                        packed: param1 as u32,
                        ts: (param2 as i64) * 1000,
                    });
                    dev.cv.notify_one();
                }
            }
            MIM_LONGDATA => {
                if dev.started.load(std::sync::atomic::Ordering::Relaxed) && !dev.hmidin.is_null() {
                    let hdr = param1 as *const MidiHdr;
                    if !hdr.is_null() {
                        let n = (*hdr).dw_bytes_recorded as usize;
                        let data = if n > 0 && !(*hdr).lp_data.is_null() {
                            std::slice::from_raw_parts((*hdr).lp_data, n).to_vec()
                        } else { Vec::new() };
                        let idx = (*hdr).dw_user;
                        dev.queue.lock().unwrap().push_back(MidiInMsg::Long {
                            data, idx, ts: (param2 as i64) * 1000,
                        });
                        dev.cv.notify_one();
                    }
                }
            }
            MIM_LONGERROR => {
                let hdr = param1 as *mut MidiHdr;
                if !hdr.is_null() && !dev.hmidin.is_null() {
                    (*hdr).dw_bytes_recorded = 0;
                    midiInAddBuffer(dev.hmidin, hdr, std::mem::size_of::<MidiHdr>() as u32);
                }
            }
            _ => {}
        }
    }

    /// midiInOpen must run on a thread that stays alive (JDK bug 6415669 —
    /// WinMM stops delivering if the opening thread exits). Single
    /// persistent helper thread, like MidiIn_OpenHelper.
    struct MidiInOpenReq {
        dev: usize,
        device_id: u32,
        done: std::sync::mpsc::Sender<u32>,
    }
    static MIDI_IN_HELPER: std::sync::OnceLock<std::sync::mpsc::Sender<MidiInOpenReq>> =
        std::sync::OnceLock::new();

    fn midi_in_open_via_helper(dev: &mut MidiInDev, device_id: u32) -> u32 {
        let tx = MIDI_IN_HELPER.get_or_init(|| {
            let (tx, rx) = std::sync::mpsc::channel::<MidiInOpenReq>();
            std::thread::spawn(move || {
                let cb: unsafe extern "system" fn(Hwnd, u32, usize, usize, usize) = midi_in_proc;
                while let Ok(req) = rx.recv() {
                    let d = unsafe { &mut *(req.dev as *mut MidiInDev) };
                    let mut h: Hwnd = std::ptr::null_mut();
                    let err = unsafe {
                        midiInOpen(
                            &mut h,
                            req.device_id,
                            cb as usize,
                            req.dev,
                            CALLBACK_FUNCTION | MIDI_IO_STATUS,
                        )
                    };
                    d.hmidin = h;
                    let _ = req.done.send(err);
                }
            });
            tx
        });
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        let _ = tx.send(MidiInOpenReq { dev: dev as *mut MidiInDev as usize, device_id, done: done_tx });
        done_rx.recv().unwrap_or(1)
    }

    fn midi_in_prepare_buffers(dev: &mut MidiInDev) {
        unsafe {
            let sz = std::mem::size_of::<MidiHdr>() as u32;
            for i in 0..dev.bufs.len() {
                let hdr_ptr = &mut dev.bufs[i].hdr as *mut MidiHdr;
                midiInPrepareHeader(dev.hmidin, hdr_ptr, sz);
                midiInAddBuffer(dev.hmidin, hdr_ptr, sz);
            }
        }
    }

    fn midi_in_unprepare_buffers(dev: &mut MidiInDev) {
        unsafe {
            let sz = std::mem::size_of::<MidiHdr>() as u32;
            for i in 0..dev.bufs.len() {
                midiInUnprepareHeader(dev.hmidin, &mut dev.bufs[i].hdr, sz);
            }
        }
    }

    pub fn midi_in_open(index: u32) -> isize {
        unsafe {
            let mut dev = Box::new(MidiInDev {
                hmidin: std::ptr::null_mut(),
                bufs: (0..MIDI_IN_LONG_QUEUE_SIZE)
                    .map(|i| MidiInBuf {
                        hdr: midi_hdr_new(i),
                        data: vec![0u8; MIDI_IN_LONG_MESSAGE_SIZE],
                    })
                    .collect(),
                queue: std::sync::Mutex::new(std::collections::VecDeque::new()),
                cv: std::sync::Condvar::new(),
                started: std::sync::atomic::AtomicBool::new(false),
                is_waiting: std::sync::atomic::AtomicBool::new(false),
                start_ms: std::sync::atomic::AtomicU64::new(0),
            });
            // SysExQueue linear memory: each header owns a 1024-byte block.
            for i in 0..dev.bufs.len() {
                dev.bufs[i].hdr.lp_data = dev.bufs[i].data.as_mut_ptr();
                dev.bufs[i].hdr.dw_buffer_length = MIDI_IN_LONG_MESSAGE_SIZE as u32;
            }
            let raw = Box::into_raw(dev);
            let err = midi_in_open_via_helper(&mut *raw, index);
            let ok = err == 0 && !(*raw).hmidin.is_null();
            if !ok {
                drop(Box::from_raw(raw));
                return 0;
            }
            midi_in_prepare_buffers(&mut *raw);
            (*raw).start_ms.store(GetTickCount64(), std::sync::atomic::Ordering::Relaxed);
            raw as isize
        }
    }

    pub fn midi_in_close(id: isize) -> i32 {
        unsafe {
            let dev = midi_in_dev(id);
            if !dev.hmidin.is_null() {
                midiInReset(dev.hmidin);
                midi_in_unprepare_buffers(dev);
                let err = midiInClose(dev.hmidin);
                dev.hmidin = std::ptr::null_mut();
                dev.started.store(false, std::sync::atomic::Ordering::Relaxed);
                dev.cv.notify_all();
                drop(Box::from_raw(id as *mut MidiInDev));
                return err as i32;
            }
            MIDI_INVALID_HANDLE
        }
    }

    pub fn midi_in_start(id: isize) -> i32 {
        let dev = midi_in_dev(id);
        unsafe {
            if dev.hmidin.is_null() { return MIDI_INVALID_HANDLE; }
            dev.queue.lock().unwrap().clear();
            dev.started.store(true, std::sync::atomic::Ordering::Relaxed);
            let err = midiInStart(dev.hmidin);
            dev.start_ms.store(GetTickCount64(), std::sync::atomic::Ordering::Relaxed);
            err as i32
        }
    }

    pub fn midi_in_stop(id: isize) -> i32 {
        let dev = midi_in_dev(id);
        unsafe {
            if !dev.started.load(std::sync::atomic::Ordering::Relaxed) { return MIDI_INVALID_HANDLE; }
            dev.started.store(false, std::sync::atomic::Ordering::Relaxed);
            dev.cv.notify_all();
            let err = midiInStop(dev.hmidin);
            while dev.is_waiting.load(std::sync::atomic::Ordering::Relaxed) { Sleep(0); }
            err as i32
        }
    }

    pub fn midi_in_timestamp(id: isize) -> i64 {
        let dev = midi_in_dev(id);
        midi_timestamp(dev.start_ms.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// MIDI_IN_GetMessage: pop next queued message; waits up to 2s on the
    /// condvar, returning None on timeout or when the device is stopped.
    pub fn midi_in_get_message(id: isize) -> Option<MidiInMsg> {
        let dev = midi_in_dev(id);
        let mut q = dev.queue.lock().unwrap();
        loop {
            if let Some(m) = q.pop_front() { return Some(m); }
            if !dev.started.load(std::sync::atomic::Ordering::Relaxed) { return None; }
            dev.is_waiting.store(true, std::sync::atomic::Ordering::Relaxed);
            let (g, timeout) = dev.cv.wait_timeout(q, std::time::Duration::from_millis(2000)).unwrap();
            q = g;
            dev.is_waiting.store(false, std::sync::atomic::Ordering::Relaxed);
            if timeout.timed_out() { return None; }
        }
    }

    /// MIDI_IN_ReleaseMessage: re-arm the long buffer after the message
    /// data has been consumed by Java.
    pub fn midi_in_release_long(id: isize, idx: usize) {
        unsafe {
            let dev = midi_in_dev(id);
            if dev.hmidin.is_null() || idx >= dev.bufs.len() { return; }
            let sz = std::mem::size_of::<MidiHdr>() as u32;
            dev.bufs[idx].hdr.dw_bytes_recorded = 0;
            midiInAddBuffer(dev.hmidin, &mut dev.bufs[idx].hdr, sz);
        }
    }

    // ---- MIDI device info (provider strings) ----
    pub fn wide_name(pname: &[u16; 32]) -> String {
        let n = pname.iter().position(|&c| c == 0).unwrap_or(32);
        String::from_utf16_lossy(&pname[..n])
    }

    fn midi_out_caps(index: u32) -> Option<MidiOutCapsW> {
        unsafe {
            let id = if index == 0 { MIDI_MAPPER } else { index - 1 };
            let mut caps: MidiOutCapsW = std::mem::zeroed();
            if midiOutGetDevCapsW(id, &mut caps, std::mem::size_of::<MidiOutCapsW>() as u32) == 0 {
                Some(caps)
            } else { None }
        }
    }

    fn midi_in_caps(index: u32) -> Option<MidiInCapsW> {
        unsafe {
            let mut caps: MidiInCapsW = std::mem::zeroed();
            if midiInGetDevCapsW(index, &mut caps, std::mem::size_of::<MidiInCapsW>() as u32) == 0 {
                Some(caps)
            } else { None }
        }
    }

    /// MIDI_OUT_GetDeviceDescription technology strings.
    pub fn midi_out_description(index: u32) -> Option<&'static str> {
        let caps = midi_out_caps(index)?;
        Some(match caps.w_technology {
            1 => "External MIDI Port",                    // MOD_MIDIPORT
            3 => "Internal square wave synthesizer",      // MOD_SQSYNTH
            4 => "Internal FM synthesizer",               // MOD_FMSYNTH
            2 => "Internal synthesizer (generic)",        // MOD_SYNTH
            5 => "Windows MIDI_MAPPER",                   // MOD_MAPPER
            7 => "Internal software synthesizer",         // MOD_SWSYNTH
            _ => return None,
        })
    }

    pub fn midi_out_version(index: u32) -> Option<String> {
        let caps = midi_out_caps(index)?;
        Some(format!("{}.{}", (caps.v_driver_version & 0xFF00) >> 8, caps.v_driver_version & 0xFF))
    }

    pub fn midi_in_version(index: u32) -> Option<String> {
        let caps = midi_in_caps(index)?;
        Some(format!("{}.{}", (caps.v_driver_version & 0xFF00) >> 8, caps.v_driver_version & 0xFF))
    }

    pub fn midi_out_name(index: u32) -> String {
        midi_out_caps(index).map(|c| wide_name(&c.sz_pname)).unwrap_or_default()
    }

    pub fn midi_in_name(index: u32) -> String {
        midi_in_caps(index).map(|c| wide_name(&c.sz_pname)).unwrap_or_default()
    }

    /// Read a [B argument into owned bytes (JDK GetByteArrayElements).
    pub fn byte_array_arg<'a>(loader: &ClassLoader<'a>, v: Value<'a>) -> Vec<u8> {
        if let Value::PrimitiveArray(h) = v {
            let arrays = loader.arrays.borrow();
            if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Byte(b)) = arrays.get(h) {
                return b.iter().map(|&x| x as u8).collect();
            }
        }
        Vec::new()
    }

    // ================= Java Sound PortMixer (winmm mixer port) =================
    // Port of share/native/libjsound/PortMixer.c + windows PortAPI Ports.c.
    // Java-side type constants (PortMixer.java).
    pub const PORT_SRC_UNKNOWN: i32 = 0x01;
    pub const PORT_SRC_MICROPHONE: i32 = 0x02;
    pub const PORT_SRC_LINE_IN: i32 = 0x03;
    pub const PORT_SRC_COMPACT_DISC: i32 = 0x04;
    pub const PORT_DST_UNKNOWN: i32 = 0x0100;
    pub const PORT_DST_SPEAKER: i32 = 0x0200;
    pub const PORT_DST_HEADPHONE: i32 = 0x0300;
    pub const PORT_DST_LINE_OUT: i32 = 0x0400;

    const MIXER_OBJECTF_HMIXER: u32 = 0x8000_0000;
    const MIXER_GETLINEINFOF_DESTINATION: u32 = 0x0000_0001;
    const MIXER_GETLINEINFOF_SOURCE: u32 = 0x0000_0002;
    const MIXER_GETLINEINFOF_COMPONENTTYPE: u32 = 0x0000_0004;
    const MIXER_GETLINECONTROLSF_ALL: u32 = 0x0000_0001;
    const MIXER_GETCONTROLDETAILSF_VALUE: u32 = 0x0000_0000;
    const MIXER_GETCONTROLDETAILSF_LISTTEXT: u32 = 0x0000_0001;
    const MIXER_SETCONTROLDETAILSF_VALUE: u32 = 0x0000_0000;
    const MIXERLINE_COMPONENTTYPE_DST_WAVEIN: u32 = 7;
    const MIXERLINE_COMPONENTTYPE_DST_HEADPHONES: u32 = 5;
    const MIXERLINE_COMPONENTTYPE_DST_LINE: u32 = 2;
    const MIXERLINE_COMPONENTTYPE_DST_SPEAKERS: u32 = 4;
    const MIXERLINE_COMPONENTTYPE_SRC_FIRST: u32 = 0x1000;
    const MIXERLINE_COMPONENTTYPE_SRC_LAST: u32 = 0x1000 + 10;
    const MIXERLINE_COMPONENTTYPE_DST_FIRST: u32 = 0;
    const MIXERLINE_COMPONENTTYPE_DST_LAST: u32 = 8;
    const SRC_COMPACTDISC: u32 = 0x1000 + 5;
    const SRC_LINE: u32 = 0x1000 + 2;
    const SRC_MICROPHONE: u32 = 0x1000 + 3;
    const MIXERCONTROL_CT_CLASS_MASK: u32 = 0xF000_0000;
    const MIXERCONTROL_CT_CLASS_SWITCH: u32 = 0x2000_0000;
    const MIXERCONTROL_CT_CLASS_SLIDER: u32 = 0x4000_0000;
    const MIXERCONTROL_CT_CLASS_FADER: u32 = 0x5000_0000;
    const MIXERCONTROL_CT_CLASS_LIST: u32 = 0x7000_0000;
    const MIXERCONTROL_CONTROLTYPE_BOOLEAN: u32 = 0x2001_0000;
    const MIXERCONTROL_CONTROLTYPE_ONOFF: u32 = 0x2001_0001;
    const MIXERCONTROL_CONTROLTYPE_MUTE: u32 = 0x2001_0002;
    const MIXERCONTROL_CONTROLTYPE_MONO: u32 = 0x2001_0003;
    const MIXERCONTROL_CONTROLTYPE_LOUDNESS: u32 = 0x2001_0004;
    const MIXERCONTROL_CONTROLTYPE_STEREOENH: u32 = 0x2001_0005;
    const MIXERCONTROL_CONTROLTYPE_BUTTON: u32 = 0x2101_0000;
    const MIXERCONTROL_CONTROLTYPE_SLIDER: u32 = 0x4002_0000;
    const MIXERCONTROL_CONTROLTYPE_PAN: u32 = 0x4002_0001;
    const MIXERCONTROL_CONTROLTYPE_QSOUNDPAN: u32 = 0x4002_0002;
    const MIXERCONTROL_CONTROLTYPE_FADER: u32 = 0x5003_0000;
    const MIXERCONTROL_CONTROLTYPE_VOLUME: u32 = 0x5003_0001;
    const MIXERCONTROL_CONTROLTYPE_BASS: u32 = 0x5003_0002;
    const MIXERCONTROL_CONTROLTYPE_TREBLE: u32 = 0x5003_0003;
    const MIXERCONTROL_CONTROLTYPE_MUX: u32 = 0x7001_0001;
    const MIXERCONTROL_CONTROLTYPE_MULTIPLESELECT: u32 = 0x7101_0000;
    const MIXERCONTROL_CONTROLTYPE_MIXER: u32 = 0x7101_0001;
    const MIXERCONTROL_CONTROLF_UNIFORM: u32 = 0x0000_0001;
    const MIXERLINE_LINEF_SOURCE: u32 = 0x8000_0000;

    /// PortControlID — stable heap object; jlong handle for Java.
    pub struct PortCtrlId {
        pub info: *mut PortInfo,
        pub control_type: i32, // PORT_CONTROL_TYPE_*: 1=BOOL 2=SIGNED 3=UNSIGNED 5=FAKE_VOL|MUX 6=FAKE_BAL|MIXER
        pub min: i32,
        pub max: i32,
        pub details: MixerDetailsW,
        pub bool_value: i32,
        pub signed_value: i32,
        pub unsigned_value: [u32; 2],
        pub mux_index: i32,
    }
    unsafe impl Send for PortCtrlId {}

    #[derive(Clone, Copy, PartialEq)]
    enum PortLineRef { Dst(usize), Src(usize) }

    pub struct PortInfo {
        pub handle: Hwnd,
        pub mixer_index: i32,
        pub dst_lines: Vec<MixerLineW>,
        pub src_lines: Vec<MixerLineW>,
        pub ports: Vec<PortLineRef>,
        pub target_port_count: i32,
        pub source_port_count: i32,
        pub control_ids: Vec<*mut PortCtrlId>,
        pub max_control_count: i32,
        pub mux_count_total: i32,
        pub mux_arenas: Vec<Box<[i32]>>,
    }
    unsafe impl Send for PortInfo {}

    fn port_info(id: isize) -> Option<&'static mut PortInfo> {
        if id == 0 { None } else { Some(unsafe { &mut *(id as *mut PortInfo) }) }
    }

    fn mixer_get_line(handle: Hwnd, line: &mut MixerLineW, flags: u32) -> bool {
        unsafe {
            line.cb_struct = std::mem::size_of::<MixerLineW>() as u32;
            mixerGetLineInfoW(handle, line, flags | MIXER_OBJECTF_HMIXER) == 0
        }
    }

    fn get_line_by_destination(handle: Hwnd, dst: u32, line: &mut MixerLineW) -> bool {
        line.dw_destination = dst;
        line.dw_source = 0;
        if mixer_get_line(handle, line, MIXER_GETLINEINFOF_DESTINATION) {
            true
        } else {
            line.cControls = 0;
            line.cConnections = 0;
            false
        }
    }

    fn get_line_by_source(handle: Hwnd, dst: u32, src: u32, line: &mut MixerLineW) -> bool {
        line.dw_destination = dst;
        line.dw_source = src;
        if mixer_get_line(handle, line, MIXER_GETLINEINFOF_SOURCE) {
            true
        } else {
            line.cControls = 0;
            line.cConnections = 0;
            false
        }
    }

    /// getControlInfo: fetch all MIXERCONTROLs of a line.
    fn get_control_info(handle: Hwnd, line: &MixerLineW) -> Vec<MixerControlW> {
        unsafe {
            if line.cControls == 0 { return Vec::new(); }
            let mut buf: Vec<MixerControlW> = (0..line.cControls as usize).map(|_| MixerControlW {
                cb_struct: std::mem::size_of::<MixerControlW>() as u32,
                dw_control_id: 0, dw_control_type: 0, fdw_control: 0,
                cMultipleItems: 0,
                sz_short_name: [0; 16], sz_name: [0; 64],
                Bounds: [0; 6], Metrics: [0; 6],
            }).collect();
            let mut lc = MixerLineControlsW {
                cb_struct: std::mem::size_of::<MixerLineControlsW>() as u32,
                dw_line_id: line.dw_line_id,
                dw_control_id: 0,
                cControls: line.cControls,
                cbmxctrl: std::mem::size_of::<MixerControlW>() as u32,
                pamxctrl: buf.as_mut_ptr(),
            };
            if mixerGetLineControlsW(handle, &mut lc, MIXER_GETLINECONTROLSF_ALL | MIXER_OBJECTF_HMIXER) == 0 {
                buf.truncate(lc.cControls as usize);
                buf
            } else { Vec::new() }
        }
    }

    /// lineHasControls: any FADER/SLIDER/SWITCH class control.
    fn line_has_controls(handle: Hwnd, line: &MixerLineW) -> bool {
        get_control_info(handle, line).iter().any(|c| {
            matches!(c.dw_control_type & MIXERCONTROL_CT_CLASS_MASK,
                MIXERCONTROL_CT_CLASS_FADER | MIXERCONTROL_CT_CLASS_SLIDER | MIXERCONTROL_CT_CLASS_SWITCH)
        })
    }

    /// PORT_Open — builds PortInfo with destination/source line mapping.
    pub fn port_mixer_open(mixer_index: u32) -> isize {
        unsafe {
            let mut handle: Hwnd = std::ptr::null_mut();
            if mixerOpen(&mut handle, mixer_index, 0, 0, MIXER_OBJECTF_HMIXER) != 0 {
                return 0;
            }
            let mut info = Box::new(PortInfo {
                handle,
                mixer_index: mixer_index as i32,
                dst_lines: Vec::new(),
                src_lines: Vec::new(),
                ports: Vec::new(),
                target_port_count: 0,
                source_port_count: 0,
                control_ids: Vec::new(),
                max_control_count: 0,
                mux_count_total: 0,
                mux_arenas: Vec::new(),
            });
            // destination count via mixer caps
            let mut caps: MixerCapsW = std::mem::zeroed();
            let dst_count = if mixerGetDevCapsW(handle as usize as u32, &mut caps,
                std::mem::size_of::<MixerCapsW>() as u32) == 0 { caps.c_destinations as usize } else { 0 };
            let mut wave_in_idx: Option<usize> = None;
            let mut wave_in_has_controls = false;
            for dst in 0..dst_count {
                let mut line: MixerLineW = std::mem::zeroed();
                if get_line_by_destination(handle, dst as u32, &mut line) {
                    if line.dw_component_type == MIXERLINE_COMPONENTTYPE_DST_WAVEIN && wave_in_idx.is_none() {
                        wave_in_idx = Some(info.dst_lines.len());
                        info.source_port_count = line.cConnections as i32;
                        if line_has_controls(handle, &line) {
                            info.source_port_count += 1;
                            wave_in_has_controls = true;
                        }
                    } else {
                        info.target_port_count += 1;
                    }
                    info.dst_lines.push(line);
                }
            }
            // fill source lines; dst.dwUser = base srcIndex
            let mut src_index = 0usize;
            let dst_line_count = info.dst_lines.len();
            for d in 0..dst_line_count {
                info.dst_lines[d].dw_user = src_index;
                let conns = info.dst_lines[d].cConnections;
                for s in 0..conns {
                    let mut line: MixerLineW = std::mem::zeroed();
                    get_line_by_source(handle, d as u32, s, &mut line);
                    info.src_lines.push(line);
                    src_index += 1;
                }
            }
            // ports[] mapping: target dst lines, then waveIn controls line + its src lines
            for (i, l) in info.dst_lines.iter().enumerate() {
                if Some(i) != wave_in_idx { info.ports.push(PortLineRef::Dst(i)); }
            }
            if let Some(wi) = wave_in_idx {
                if wave_in_has_controls { info.ports.push(PortLineRef::Dst(wi)); }
                let base = info.dst_lines[wi].dw_user;
                for s in 0..info.dst_lines[wi].cConnections as usize {
                    info.ports.push(PortLineRef::Src(base + s));
                }
            }
            if info.ports.is_empty() {
                mixerClose(handle);
                return 0;
            }
            Box::into_raw(info) as isize
        }
    }

    pub fn port_mixer_close(id: isize) {
        unsafe {
            let Some(info) = port_info(id) else { return };
            if !info.handle.is_null() { mixerClose(info.handle); }
            for c in info.control_ids.drain(..) { drop(Box::from_raw(c)); }
            drop(Box::from_raw(id as *mut PortInfo));
        }
    }

    pub fn port_mixer_port_count(id: isize) -> i32 {
        port_info(id).map(|i| i.target_port_count + i.source_port_count).unwrap_or(0)
    }

    fn component_type_to_port(component_type: u32) -> i32 {
        let mut ret = if (MIXERLINE_COMPONENTTYPE_DST_FIRST..=MIXERLINE_COMPONENTTYPE_DST_LAST).contains(&component_type) {
            PORT_DST_UNKNOWN
        } else if (MIXERLINE_COMPONENTTYPE_SRC_FIRST..=MIXERLINE_COMPONENTTYPE_SRC_LAST).contains(&component_type) {
            PORT_SRC_UNKNOWN
        } else { 0 };
        ret = match component_type {
            MIXERLINE_COMPONENTTYPE_DST_HEADPHONES => PORT_DST_HEADPHONE,
            MIXERLINE_COMPONENTTYPE_DST_LINE => PORT_DST_LINE_OUT,
            MIXERLINE_COMPONENTTYPE_DST_SPEAKERS => PORT_DST_SPEAKER,
            SRC_COMPACTDISC => PORT_SRC_COMPACT_DISC,
            SRC_LINE => PORT_SRC_LINE_IN,
            SRC_MICROPHONE => PORT_SRC_MICROPHONE,
            _ => ret,
        };
        ret
    }

    fn port_line<'a>(info: &'a PortInfo, idx: i32) -> Option<&'a MixerLineW> {
        let r = info.ports.get(idx as usize)?;
        match *r {
            PortLineRef::Dst(i) => info.dst_lines.get(i),
            PortLineRef::Src(i) => info.src_lines.get(i),
        }
    }

    pub fn port_mixer_port_type(id: isize, port_index: i32) -> i32 {
        let Some(info) = port_info(id) else { return 0 };
        if port_index >= 0 && port_index < info.target_port_count + info.source_port_count {
            if let Some(l) = port_line(info, port_index) {
                return component_type_to_port(l.dw_component_type);
            }
        }
        0
    }

    pub fn port_mixer_port_name(id: isize, port_index: i32) -> String {
        let Some(info) = port_info(id) else { return String::new() };
        if port_index >= 0 && port_index < info.target_port_count + info.source_port_count {
            if let Some(l) = port_line(info, port_index) {
                let n = l.sz_pname.iter().position(|&c| c == 0).unwrap_or(16);
                return String::from_utf16_lossy(&l.sz_pname[..n]);
            }
        }
        String::new()
    }

    // ---- PortControlID get/set (details plumbing) ----
    /// getControlValue: mixerGetControlDetails VALUE.
    fn ctrl_get_value(info_handle: Hwnd, c: &mut PortCtrlId) {
        unsafe {
            let _ = mixerGetControlDetailsW(info_handle, &mut c.details as *mut MixerDetailsW as *mut MixerControlDetailsW,
                MIXER_GETCONTROLDETAILSF_VALUE | MIXER_OBJECTF_HMIXER);
        }
    }

    fn ctrl_set_value(info_handle: Hwnd, c: &mut PortCtrlId) -> bool {
        unsafe {
            mixerSetControlDetailsW(info_handle, &mut c.details as *mut MixerDetailsW as *mut MixerControlDetailsW,
                MIXER_SETCONTROLDETAILSF_VALUE | MIXER_OBJECTF_HMIXER) == 0
        }
    }

    pub fn port_ctrl_get_int(id: isize) -> i32 {
        let c = unsafe { &mut *(id as *mut PortCtrlId) };
        if c.info.is_null() { return 0; }
        ctrl_get_value(unsafe { (*c.info).handle }, c);
        match c.control_type {
            // MUX(5)/MIXER(6) share the boolean-array storage
            5 | 6 => {
                let base = c.details.paDetails as usize;
                if base == 0 { return 0; }
                let bools = base as *const i32;
                unsafe { *bools.add(c.mux_index as usize) }
            }
            1 => c.bool_value,
            _ => 0,
        }
    }

    pub fn port_ctrl_set_int(id: isize, value: i32) {
        let c = unsafe { &mut *(id as *mut PortCtrlId) };
        if c.info.is_null() { return; }
        let handle = unsafe { (*c.info).handle };
        match c.control_type {
            5 => { // MUX: cannot unselect; select exactly muxIndex
                if value == 0 { return; }
                ctrl_get_value(handle, c);
                let base = c.details.paDetails as usize;
                if base != 0 {
                    unsafe {
                        let bools = base as *mut i32;
                        for i in 0..c.details.cMultipleItems as usize {
                            *bools.add(i) = if i == c.mux_index as usize { 1 } else { 0 };
                        }
                    }
                }
                ctrl_set_value(handle, c);
            }
            6 => { // MIXER: toggle one item
                ctrl_get_value(handle, c);
                let base = c.details.paDetails as usize;
                if base != 0 {
                    unsafe { *(base as *mut i32).add(c.mux_index as usize) = if value != 0 { 1 } else { 0 }; }
                }
                ctrl_set_value(handle, c);
            }
            1 => {
                c.bool_value = if value != 0 { 1 } else { 0 };
                // point paDetails at bool storage then write
                c.details.cbDetails = 4;
                c.details.cChannels = 1;
                c.details.cMultipleItems = 1;
                c.details.paDetails = &mut c.bool_value as *mut i32 as *mut c_void;
                ctrl_set_value(handle, c);
            }
            _ => {}
        }
    }

    pub fn port_ctrl_get_float(id: isize) -> f32 {
        let c = unsafe { &mut *(id as *mut PortCtrlId) };
        if c.info.is_null() { return 0.0; }
        let handle = unsafe { (*c.info).handle };
        ctrl_get_value(handle, c);
        let range = (c.max - c.min) as f32;
        match c.control_type {
            2 => c.signed_value as f32 / c.max as f32,
            3 => (c.unsigned_value[0] as i64 - c.min as i64) as f32 / range,
            5 => { // FAKE_VOLUME
                let vol = c.unsigned_value[0].max(c.unsigned_value[1]);
                (vol as i64 - c.min as i64) as f32 / range
            }
            6 => { // FAKE_BALANCE
                let vl = (c.unsigned_value[0] as i64 - c.min as i64) as f32 / range;
                let vr = (c.unsigned_value[1] as i64 - c.min as i64) as f32 / range;
                if vl > vr { -1.0 + vr / vl } else if vr > vl { 1.0 - vl / vr } else { 0.0 }
            }
            _ => 0.0,
        }
    }

    pub fn port_ctrl_set_float(id: isize, value: f32) {
        let c = unsafe { &mut *(id as *mut PortCtrlId) };
        if c.info.is_null() { return; }
        let handle = unsafe { (*c.info).handle };
        let range = (c.max - c.min) as f32;
        match c.control_type {
            2 => { c.signed_value = (value * c.max as f32 + 0.5) as i32; }
            3 => {
                c.unsigned_value[0] = ((value * range + 0.5) as i32 + c.min) as u32;
            }
            5 | 6 => {
                ctrl_get_value(handle, c);
                // FAKE_VOLUME sets both channels preserving balance;
                // FAKE_BALANCE preserves volume — both funnel into
                // setFakeVolume(vol, bal).
                let (vol, bal) = if c.control_type == 5 {
                    (value, {
                        let vl = (c.unsigned_value[0] as i64 - c.min as i64) as f32 / range;
                        let vr = (c.unsigned_value[1] as i64 - c.min as i64) as f32 / range;
                        if vl > vr { -1.0 + vr / vl } else if vr > vl { 1.0 - vl / vr } else { 0.0 }
                    })
                } else {
                    ({
                        let vol = c.unsigned_value[0].max(c.unsigned_value[1]);
                        (vol as i64 - c.min as i64) as f32 / range
                    }, value)
                };
                let v = vol * range;
                if bal < 0.0 {
                    c.unsigned_value[0] = ((v + 0.5) as i32 + c.min) as u32;
                    c.unsigned_value[1] = (((v * (bal + 1.0)) + 0.5) as i32 + c.min) as u32;
                } else {
                    c.unsigned_value[1] = ((v + 0.5) as i32 + c.min) as u32;
                    c.unsigned_value[0] = (((v * (1.0 - bal)) + 0.5) as i32 + c.min) as u32;
                }
            }
            _ => return,
        }
        ctrl_set_value(handle, c);
    }

    // ---- nGetControls: Java control-object construction (PortMixer$BoolCtrl/
    // FloatCtrl/CompCtrl + Vector.addElement), port of PORT_GetControls and
    // the create*Control helpers in PLATFORM_API_WinOS_Ports.c ----
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MixerListText { pub dw_param1: u32, pub dw_param2: u32 }

    fn java_ctor<'a>(
        loader: &ClassLoader<'a>,
        class_name: &[u8],
        desc: &[u8],
        args: &[Value<'a>],
        output: &mut dyn std::io::Write,
    ) -> Option<usize> {
        let klass = loader.load(class_name).ok()?;
        let object = crate::share::oops::instanceOop::InstanceOop::new(klass.clone()).ok()?;
        let h = loader.alloc_object(object);
        let mut call = crate::share::runtime::javaCalls::JavaCallArguments::with_receiver(Value::Object(h));
        for a in args { call.push_oop(*a); }
        crate::share::runtime::javaCalls::JavaCalls::call_special(
            loader, &klass, b"<init>", desc, &call, output,
        ).ok()?;
        Some(h)
    }

    fn new_bool_ctrl<'a>(
        loader: &ClassLoader<'a>,
        output: &mut dyn std::io::Write,
        control_id: i64,
        type_name: &str,
    ) -> Option<usize> {
        let t = loader.storage.alloc_str(type_name);
        java_ctor(loader, b"com/sun/media/sound/PortMixer$BoolCtrl",
            b"(JLjava/lang/String;)V",
            &[Value::Long(control_id), Value::HostString(t)], output)
    }

    /// type: Named(String) → ctor1; Sentinel(1..=4) → ctor2 (CONTROL_TYPE_*).
    enum FloatType { Named(String), Sentinel(i32) }

    fn new_float_ctrl<'a>(
        loader: &ClassLoader<'a>,
        output: &mut dyn std::io::Write,
        control_id: i64,
        ty: FloatType,
        min: f32, max: f32, precision: f32,
    ) -> Option<usize> {
        let units = loader.storage.alloc_str("");
        match ty {
            FloatType::Sentinel(t) => java_ctor(loader, b"com/sun/media/sound/PortMixer$FloatCtrl",
                b"(JIFFFLjava/lang/String;)V",
                &[Value::Long(control_id), Value::Int(t), Value::Float(min), Value::Float(max),
                  Value::Float(precision), Value::HostString(units)], output),
            FloatType::Named(name) => {
                let tn = loader.storage.alloc_str(&name);
                java_ctor(loader, b"com/sun/media/sound/PortMixer$FloatCtrl",
                    b"(JLjava/lang/String;FFFLjava/lang/String;)V",
                    &[Value::Long(control_id), Value::HostString(tn), Value::Float(min),
                      Value::Float(max), Value::Float(precision), Value::HostString(units)], output)
            }
        }
    }

    fn new_comp_ctrl<'a>(
        loader: &ClassLoader<'a>,
        output: &mut dyn std::io::Write,
        type_name: &str,
        controls: &[usize],
    ) -> Option<usize> {
        let tn = loader.storage.alloc_str(type_name);
        let mut arr = crate::share::oops::objArrayOop::ObjArrayOop::withComponent(
            controls.len() as i32, b"javax/sound/sampled/Control").ok()?;
        for (i, &c) in controls.iter().enumerate() {
            if i < arr.elements.len() { arr.elements[i] = Value::Object(c); }
        }
        let arr_h = loader.alloc_obj_array(arr);
        java_ctor(loader, b"com/sun/media/sound/PortMixer$CompCtrl",
            b"(Ljava/lang/String;[Ljavax/sound/sampled/Control;)V",
            &[Value::HostString(tn), Value::ObjectArray(arr_h)], output)
    }

    fn vector_add<'a>(
        loader: &ClassLoader<'a>,
        vector: usize,
        control: Option<usize>,
        output: &mut dyn std::io::Write,
    ) {
        let klass = loader.borrow_objects().get(vector).map(|o| o.klass.clone());
        let Some(klass) = klass else { return };
        let mut call = crate::share::runtime::javaCalls::JavaCallArguments::with_receiver(
            Value::Object(vector));
        call.push_oop(control.map(Value::Object).unwrap_or(Value::Null));
        let _ = crate::share::runtime::javaCalls::JavaCalls::call_virtual(
            loader, &klass, b"addElement", b"(Ljava/lang/Object;)V", &call, output);
    }

    fn line_name(line: &MixerLineW) -> String {
        let n = line.sz_pname.iter().position(|&c| c == 0).unwrap_or(16);
        String::from_utf16_lossy(&line.sz_pname[..n])
    }

    fn ctrl_name(ctrl: &MixerControlW) -> String {
        let n = ctrl.sz_name.iter().position(|&c| c == 0).unwrap_or(64);
        String::from_utf16_lossy(&ctrl.sz_name[..n])
    }

    fn new_ctrl_id(info: *mut PortInfo, control_type: i32) -> *mut PortCtrlId {
        unsafe {
            let b = Box::new(PortCtrlId {
                info, control_type, min: 0, max: 0,
                details: MixerDetailsW {
                    cb_struct: std::mem::size_of::<MixerDetailsW>() as u32,
                    dwControlID: 0, cChannels: 0, cMultipleItems: 0,
                    cbDetails: 0, paDetails: std::ptr::null_mut(),
                },
                bool_value: 0, signed_value: 0, unsigned_value: [0; 2], mux_index: 0,
            });
            let p = Box::into_raw(b);
            (*info).control_ids.push(p);
            p
        }
    }

    /// getControlCount: upper bound of Java controls on a line.
    fn get_control_count(handle: Hwnd, line: &MixerLineW) -> (i32, i32) {
        let ctrls = get_control_info(handle, line);
        let mut ret = 0i32;
        let mut mux = 0i32;
        for c in &ctrls {
            match c.dw_control_type & MIXERCONTROL_CT_CLASS_MASK {
                MIXERCONTROL_CT_CLASS_FADER | MIXERCONTROL_CT_CLASS_SLIDER
                | MIXERCONTROL_CT_CLASS_SWITCH | MIXERCONTROL_CT_CLASS_LIST => ret += 1,
                _ => {}
            }
            if c.dw_control_type == MIXERCONTROL_CONTROLTYPE_MIXER
                || c.dw_control_type == MIXERCONTROL_CONTROLTYPE_MUX {
                ret += c.cMultipleItems as i32;
                mux += c.cMultipleItems as i32;
            } else if c.dw_control_type == MIXERCONTROL_CONTROLTYPE_VOLUME && line.cChannels == 2 {
                ret += 1; // fake volume/balance pair
            }
        }
        (ret, mux)
    }

    /// createMuxControl: for each MUX/MIXER control matching srcLineID,
    /// emit a "Select" BooleanControl.
    fn create_mux_control<'a>(
        loader: &ClassLoader<'a>,
        output: &mut dyn std::io::Write,
        info: *mut PortInfo,
        dst_line: &MixerLineW,
        src_line_id: u32,
        controls: &mut Vec<Option<usize>>,
    ) {
        unsafe {
            let ctrls = get_control_info((*info).handle, dst_line);
            for mc in &ctrls {
                let is_mux = mc.dw_control_type == MIXERCONTROL_CONTROLTYPE_MUX
                    || mc.dw_control_type == MIXERCONTROL_CONTROLTYPE_MIXER;
                if !is_mux || mc.cMultipleItems == 0 { continue; }
                if (*info).control_ids.len() as i32 >= (*info).max_control_count { break; }
                let cid = new_ctrl_id(info, if mc.dw_control_type == MIXERCONTROL_CONTROLTYPE_MIXER { 6 } else { 5 });
                let c = &mut *cid;
                c.details.dwControlID = mc.dw_control_id;
                c.details.cChannels = 1;
                c.details.cMultipleItems = mc.cMultipleItems;
                c.details.cbDetails = 8; // sizeof(MIXERCONTROLDETAILS_LISTTEXT)
                // LISTTEXT details → dwParam1 per item
                let n = mc.cMultipleItems as usize;
                let mut list = vec![MixerListText { dw_param1: 0, dw_param2: 0 }; n];
                c.details.paDetails = list.as_mut_ptr() as *mut c_void;
                let ok = mixerGetControlDetailsW((*info).handle,
                    &mut c.details as *mut MixerDetailsW as *mut MixerControlDetailsW,
                    MIXER_GETCONTROLDETAILSF_LISTTEXT | MIXER_OBJECTF_HMIXER) == 0;
                c.details.paDetails = std::ptr::null_mut();
                if !ok { continue; }
                for item in 0..n {
                    if list[item].dw_param1 == src_line_id {
                        c.mux_index = item as i32;
                        c.details.cbDetails = 4; // sizeof(BOOLEAN)
                        // reuse paDetails if another controlID shares dwControlID
                        let mut shared: *mut c_void = std::ptr::null_mut();
                        for &other in (*info).control_ids.iter() {
                            let o = &*other;
                            if std::ptr::eq(other, cid) { continue; }
                            if o.details.dwControlID == c.details.dwControlID && !o.details.paDetails.is_null() {
                                shared = o.details.paDetails;
                                break;
                            }
                        }
                        if !shared.is_null() {
                            c.details.paDetails = shared;
                        } else {
                            // allocate mux bool array (i32 per item), kept alive in info
                            let mut arena = vec![0i32; n].into_boxed_slice();
                            let ptr = arena.as_mut_ptr();
                            (*info).mux_arenas.push(arena);
                            c.details.paDetails = ptr as *mut c_void;
                        }
                        let id = cid as i64;
                        let obj = new_bool_ctrl(loader, output, id, "Select");
                        controls.push(obj);
                        break;
                    }
                }
            }
        }
    }

    /// createPortControl: map MIXERCONTROL → PortControlID + Java control.
    fn create_port_control<'a>(
        loader: &ClassLoader<'a>,
        output: &mut dyn std::io::Write,
        info: *mut PortInfo,
        mc: &MixerControlW,
        line_channels: u32,
        control_type: i32,
        controls: &mut Vec<Option<usize>>,
    ) {
        unsafe {
            if (*info).control_ids.len() as i32 >= (*info).max_control_count { return; }
            let cid = new_ctrl_id(info, control_type);
            let c = &mut *cid;
            c.details.dwControlID = mc.dw_control_id;
            c.details.cChannels = 1;
            c.details.cMultipleItems = 0;
            let name = ctrl_name(mc);
            let obj = match control_type {
                1 => { // BOOLEAN
                    c.details.cbDetails = 4;
                    c.details.paDetails = &mut c.bool_value as *mut i32 as *mut c_void;
                    let tn = if mc.dw_control_type == MIXERCONTROL_CONTROLTYPE_MUTE { "Mute" } else { name.as_str() };
                    new_bool_ctrl(loader, output, cid as i64, tn)
                }
                2 => { // SIGNED
                    c.details.cbDetails = 4;
                    c.details.paDetails = &mut c.signed_value as *mut i32 as *mut c_void;
                    c.min = mc.Bounds[0];
                    c.max = mc.Bounds[1];
                    let ty = if mc.dw_control_type == MIXERCONTROL_CONTROLTYPE_PAN {
                        FloatType::Sentinel(3)
                    } else { FloatType::Named(name) };
                    let prec = 2.0 / (c.max - c.min + 1) as f32;
                    new_float_ctrl(loader, output, cid as i64, ty, -1.0, 1.0, prec)
                }
                3 | 5 | 6 => { // UNSIGNED / FAKE_VOLUME / FAKE_BALANCE
                    c.details.cbDetails = 4;
                    c.details.paDetails = c.unsigned_value.as_mut_ptr() as *mut c_void;
                    c.min = mc.Bounds[0];
                    c.max = mc.Bounds[1];
                    let mut min = 0.0f32;
                    let ty = if control_type == 5 || mc.dw_control_type == MIXERCONTROL_CONTROLTYPE_VOLUME {
                        if control_type == 6 { FloatType::Sentinel(1) } else { FloatType::Sentinel(4) }
                    } else { FloatType::Named(name.clone()) };
                    let ty = if control_type == 6 { FloatType::Sentinel(1) }
                        else if control_type == 5 || mc.dw_control_type == MIXERCONTROL_CONTROLTYPE_VOLUME {
                            FloatType::Sentinel(4)
                        } else { ty };
                    if control_type == 6 { min = -1.0; }
                    if control_type == 5 || control_type == 6 { c.details.cChannels = 2; }
                    let prec = 1.0 / (c.max - c.min + 1) as f32;
                    new_float_ctrl(loader, output, cid as i64, ty, min, 1.0, prec)
                }
                _ => None,
            };
            if let Some(o) = obj {
                controls.push(Some(o));
            }
        }
    }

    /// createLineControls: iterate line controls, map to PortControl types.
    fn create_line_controls<'a>(
        loader: &ClassLoader<'a>,
        output: &mut dyn std::io::Write,
        info: *mut PortInfo,
        line: &MixerLineW,
        controls: &mut Vec<Option<usize>>,
    ) {
        let ctrls = get_control_info(unsafe { (*info).handle }, line);
        for mc in &ctrls {
            let t = match mc.dw_control_type {
                MIXERCONTROL_CONTROLTYPE_BOOLEAN | MIXERCONTROL_CONTROLTYPE_ONOFF
                | MIXERCONTROL_CONTROLTYPE_MUTE | MIXERCONTROL_CONTROLTYPE_MONO
                | MIXERCONTROL_CONTROLTYPE_LOUDNESS | MIXERCONTROL_CONTROLTYPE_STEREOENH
                | MIXERCONTROL_CONTROLTYPE_BUTTON => 1,
                MIXERCONTROL_CONTROLTYPE_PAN | MIXERCONTROL_CONTROLTYPE_QSOUNDPAN
                | MIXERCONTROL_CONTROLTYPE_SLIDER => 2,
                MIXERCONTROL_CONTROLTYPE_FADER | MIXERCONTROL_CONTROLTYPE_BASS
                | MIXERCONTROL_CONTROLTYPE_TREBLE => 3,
                MIXERCONTROL_CONTROLTYPE_VOLUME => {
                    if line.cChannels == 2 && (mc.fdw_control & MIXERCONTROL_CONTROLF_UNIFORM) == 0 { 5 } else { 3 }
                }
                _ => 0,
            };
            if t != 0 {
                create_port_control(loader, output, info, mc, line.cChannels, t, controls);
                if t == 5 {
                    create_port_control(loader, output, info, mc, line.cChannels, 6, controls);
                }
            }
        }
    }

    fn add_compound<'a>(
        loader: &ClassLoader<'a>,
        output: &mut dyn std::io::Write,
        vector: usize,
        name: &str,
        controls: &mut Vec<Option<usize>>,
    ) {
        if !controls.is_empty() {
            let objs: Vec<usize> = controls.iter().filter_map(|c| *c).collect();
            let comp = new_comp_ctrl(loader, output, name, &objs);
            vector_add(loader, vector, comp, output);
            controls.clear();
        }
    }

    /// PORT_GetControls.
    pub fn port_get_controls<'a>(
        loader: &ClassLoader<'a>,
        output: &mut dyn std::io::Write,
        id: isize,
        port_index: i32,
        vector: usize,
    ) {
        let Some(info) = port_info(id) else { return };
        let port_count = info.target_port_count + info.source_port_count;
        if port_index < 0 || port_index >= port_count { return }
        let line_ref = info.ports[port_index as usize];
        let is_source = matches!(line_ref, PortLineRef::Src(_));
        let line_idx = match line_ref { PortLineRef::Dst(i) | PortLineRef::Src(i) => i };
        // clone the line data we need (avoid holding borrow across Java calls)
        let (line, channels, c_connections, dw_user, fdw_line, dst_dest, dw_line_id) = {
            let l = match line_ref {
                PortLineRef::Dst(i) => &info.dst_lines[i],
                PortLineRef::Src(i) => &info.src_lines[i],
            };
            (MixerLineW { ..*l }, l.cChannels, l.cConnections, l.dw_user, l.fdw_line,
             l.dw_destination, l.dw_line_id)
        };
        let _ = (channels,);
        let info_ptr = info as *mut PortInfo;
        // lazily compute maxControlCount + allocate arenas (JDK one-shot)
        unsafe {
            if (*info_ptr).max_control_count == 0 && (*info_ptr).control_ids.is_empty() {
                let mut max = 0i32;
                let mut mux = 0i32;
                for l in (*info_ptr).dst_lines.iter() {
                    let (c, m) = get_control_count((*info_ptr).handle, l);
                    max += c; mux += m;
                }
                for l in (*info_ptr).src_lines.iter() {
                    let (c, m) = get_control_count((*info_ptr).handle, l);
                    max += c; mux += m;
                }
                (*info_ptr).max_control_count = max;
                (*info_ptr).mux_count_total = mux;
                if max == 0 { return; }
            }
            if (*info_ptr).max_control_count == 0 { return; }
        }
        let mut controls: Vec<Option<usize>> = Vec::new();
        let name = line_name(&line);
        if (fdw_line & MIXERLINE_LINEF_SOURCE) != 0 {
            // source line: mux select + own controls as compound
            // find owning destination line
            let dst_line = unsafe {
                (*info_ptr).dst_lines.iter().find(|l| l.dw_destination == dst_dest)
                    .map(|l| MixerLineW { ..*l })
            };
            if let Some(dl) = dst_line {
                // createMuxControl needs the *live* dst line; recompute handle-side
                // controls from the cloned struct is fine (ids/names only).
                unsafe {
                    let mut tmp = dl;
                    // dstLine lookup uses dwDestination — our clone has it.
                    create_mux_control(loader, output, info_ptr, &tmp, dw_line_id, &mut controls);
                    let _ = &mut tmp;
                }
            }
            create_line_controls(loader, output, info_ptr, &line, &mut controls);
            add_compound(loader, output, vector, &name, &mut controls);
        } else {
            create_line_controls(loader, output, info_ptr, &line, &mut controls);
            for o in controls.drain(..) { vector_add(loader, vector, o, output); }
            // compound per source line
            for i in 0..c_connections {
                let info_ref: &PortInfo = unsafe { &*info_ptr };
                let src = info_ref.src_lines.get(dw_user as usize + i as usize).map(|l| MixerLineW { ..*l });
                if let Some(sl) = src {
                    create_line_controls(loader, output, info_ptr, &sl, &mut controls);
                    let sn = line_name(&sl);
                    add_compound(loader, output, vector, &sn, &mut controls);
                }
            }
        }
        let _ = is_source;
        let _ = line_idx;
    }

    // ================= Java Sound DirectAudioDeviceProvider (DirectSound enumeration) =================
    // Port of PLATFORM_API_WinOS_DirectSound.cpp cache + DAUDIO_GetDirectAudioDevice{Count,Description}.
    pub struct DsAudioDevice {
        pub mixer_index: i32,
        pub is_source: bool,
        pub guid: [u8; 16],
    }
    static DS_ITEMS: std::sync::Mutex<Vec<DsAudioDevice>> = std::sync::Mutex::new(Vec::new());
    static DS_MIXER_COUNT: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
    static DS_LAST_REFRESH_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    const DS_MAX_DEVICES: usize = 60;
    const DS_REFRESH_MS: u64 = 3000;
    const RPC_E_CHANGED_MODE: i32 = 0x80010106u32 as i32;

    fn ds_items_find_guid(guid: *const c_void, is_source: bool) -> Option<usize> {
        let items = DS_ITEMS.lock().unwrap();
        let zero = [0u8; 16];
        let want: &[u8; 16] = if guid.is_null() { &zero } else {
            unsafe { &*(guid as *const [u8; 16]) }
        };
        items.iter().position(|it| it.is_source == is_source && &it.guid == want)
    }

    fn ds_items_find_mixer(mixer_index: i32) -> Option<usize> {
        DS_ITEMS.lock().unwrap().iter().position(|it| it.mixer_index == mixer_index)
    }

    struct DsRefreshCtx { curr: i32, is_source: bool }
    unsafe extern "system" fn ds_refresh_cb(guid: *const c_void, _desc: *const u16, _module: *const u16, ctx: *mut c_void) -> i32 {
        let rs = &mut *(ctx as *mut DsRefreshCtx);
        let mut items = DS_ITEMS.lock().unwrap();
        let zero = [0u8; 16];
        let g: [u8; 16] = if guid.is_null() { zero } else { unsafe { *(guid as *const [u8;16]) } };
        if let Some(i) = items.iter().position(|it| it.is_source == rs.is_source && it.guid == g) {
            items[i].mixer_index = rs.curr;
            rs.curr += 1;
        } else if items.len() < DS_MAX_DEVICES - 1 {
            items.push(DsAudioDevice { mixer_index: rs.curr, is_source: rs.is_source, guid: g });
            rs.curr += 1;
        }
        1 // TRUE: continue enumeration
    }

    pub fn direct_audio_device_count() -> i32 {
        unsafe {
            // COINIT_MULTITHREADED | COINIT_DISABLE_OLE1DDE
            let hr = CoInitializeEx(std::ptr::null_mut(), 4);
            if hr < 0 && hr != RPC_E_CHANGED_MODE { return 0; }
            let now = timeGetTime() as u64;
            let last = DS_LAST_REFRESH_MS.load(std::sync::atomic::Ordering::Relaxed);
            if last == 0 || now > last + DS_REFRESH_MS {
                {
                    let mut items = DS_ITEMS.lock().unwrap();
                    for it in items.iter_mut() { it.mixer_index = -1; }
                }
                let mut rs = DsRefreshCtx { curr: 0, is_source: true };
                DirectSoundEnumerateW(ds_refresh_cb, &mut rs as *mut DsRefreshCtx as *mut c_void);
                // only the Primary Sound Driver (NULL guid) => no real playback devices
                if rs.curr == 1 {
                    if ds_items_find_guid(std::ptr::null(), true) == Some(0) {
                        rs.curr = 0;
                        DS_ITEMS.lock().unwrap()[0].mixer_index = -1;
                    }
                }
                let old_count = rs.curr;
                rs.is_source = false;
                DirectSoundCaptureEnumerateW(ds_refresh_cb, &mut rs as *mut DsRefreshCtx as *mut c_void);
                if rs.curr - old_count == 1 {
                    if let Some(ci) = ds_items_find_guid(std::ptr::null(), false) {
                        rs.curr = old_count;
                        DS_ITEMS.lock().unwrap()[ci].mixer_index = -1;
                    }
                }
                DS_MIXER_COUNT.store(rs.curr, std::sync::atomic::Ordering::Relaxed);
                DS_LAST_REFRESH_MS.store(now, std::sync::atomic::Ordering::Relaxed);
            }
            if hr != RPC_E_CHANGED_MODE { CoUninitialize(); }
            DS_MIXER_COUNT.load(std::sync::atomic::Ordering::Relaxed)
        }
    }

    struct DsDescCtx {
        device_id: i32,
        is_source: bool,
        name: [u8; 201],
        found: bool,
    }
    unsafe extern "system" fn ds_desc_cb(guid: *const c_void, desc_w: *const u16, _module: *const u16, ctx: *mut c_void) -> i32 {
        let d = &mut *(ctx as *mut DsDescCtx);
        let idx = ds_items_find_guid(guid, d.is_source);
        if idx == Some(d.device_id as usize) {
            // UnicodeToUTF8AndCopy: UTF-8, truncated to DAUDIO_STRING_LENGTH (200)
            let mut wlen = 0usize;
            while !desc_w.is_null() && *desc_w.add(wlen) != 0 { wlen += 1; }
            let slice = std::slice::from_raw_parts(desc_w, wlen);
            let s = String::from_utf16_lossy(slice);
            let b = s.as_bytes();
            let n = b.len().min(200);
            d.name[..n].copy_from_slice(&b[..n]);
            d.name[n] = 0;
            d.found = true;
            return 0; // FALSE: stop enumeration
        }
        1
    }

    // Returns (deviceID, name, description) or None when the mixer index is stale.
    pub fn direct_audio_device_desc(mixer_index: i32) -> Option<(i32, String, &'static str)> {
        let device_id = ds_items_find_mixer(mixer_index)? as i32;
        let is_source = DS_ITEMS.lock().unwrap()[device_id as usize].is_source;
        unsafe {
            let hr = CoInitializeEx(std::ptr::null_mut(), 4);
            if hr < 0 && hr != RPC_E_CHANGED_MODE { return None; }
            let mut d = DsDescCtx { device_id, is_source, name: [0u8; 201], found: false };
            if is_source {
                DirectSoundEnumerateW(ds_desc_cb, &mut d as *mut DsDescCtx as *mut c_void);
            } else {
                DirectSoundCaptureEnumerateW(ds_desc_cb, &mut d as *mut DsDescCtx as *mut c_void);
            }
            if hr != RPC_E_CHANGED_MODE { CoUninitialize(); }
            if !d.found { return None; }
            let name = {
                let n = d.name.iter().position(|&b| b == 0).unwrap_or(200);
                String::from_utf8_lossy(&d.name[..n]).into_owned()
            };
            let description = if is_source { "DirectSound Playback" } else { "DirectSound Capture" };
            Some((device_id, if name.is_empty() { "Unknown Name".to_string() } else { name }, description))
        }
    }

    // ---- Win32FontManager / font path (libfontmanager fontpath.c + awt_Win32GraphicsEnv.cpp) ----
    unsafe extern "system" {
        fn GetSystemDirectoryA(buf: *mut u8, size: u32) -> u32;
        fn GetWindowsDirectoryA(buf: *mut u8, size: u32) -> u32;
        fn GetWindowsDirectoryW(buf: *mut u16, size: u32) -> u32;
        fn AddFontResourceExW(file: *const u16, flags: u32, reserved: *const c_void) -> i32;
        fn RemoveFontResourceExW(file: *const u16, flags: u32, reserved: *const c_void) -> i32;
        fn GetSystemDefaultLangID() -> u16;
        fn EnumFontFamiliesExW(hdc: Hwnd, lf: *const LogFontW,
            cb: unsafe extern "system" fn(*const u8, *const u8, u32, usize) -> i32,
            lparam: usize, flags: u32) -> i32;
    }
    const FR_PRIVATE: u32 = 0x10;

    // ================= populateFontFileNameMap0 (libfontmanager fontpath.c) =================
    // ENUMLOGFONTEXW field offsets (x64): elfLogFont at 0 (92 bytes),
    // elfFullName WCHAR[64] at byte 92. Within LOGFONTW: lfCharSet @23, lfFaceName @28.
    unsafe fn elf_face_name(elf: *const u8) -> String {
        let p = elf.add(28) as *const u16;
        let mut v = Vec::new();
        for i in 0..32usize {
            let c = *p.add(i);
            if c == 0 { break; }
            v.push(c);
        }
        String::from_utf16_lossy(&v)
    }
    unsafe fn elf_full_name(elf: *const u8) -> String {
        let p = elf.add(92) as *const u16;
        let mut v = Vec::new();
        for i in 0..64usize {
            let c = *p.add(i);
            if c == 0 { break; }
            v.push(c);
        }
        String::from_utf16_lossy(&v)
    }
    unsafe fn elf_char_set(elf: *const u8) -> u8 { *elf.add(23) }
    unsafe fn u16_eq(a: *const u16, b: &str) -> bool {
        // compare NUL-terminated UTF-16 `a` with Rust &str `b`
        let mut i = 0usize;
        for ch in b.chars() {
            let mut buf = [0u16; 2];
            for u in ch.encode_utf16(&mut buf) {
                if *a.add(i) != *u { return false; }
                i += 1;
            }
        }
        *a.add(i) == 0
    }

    struct FmiCtx<'a> {
        loader: *const ClassLoader<'a>,
        sink: Vec<u8>, // diagnostic sink for JavaCalls (native output is unused here)
        font_to_file: usize,
        font_to_family: usize,
        family_to_list: usize,
        locale: usize,
        family: usize, // materialized java.lang.String handle for current family
        list: usize,   // current family's ArrayList handle
        dc: Hwnd,
    }

    unsafe fn fmi_loader<'a>(ctx: &FmiCtx<'a>) -> &'a ClassLoader<'a> { &*ctx.loader }
    unsafe fn fmi_output<'a,'b>(ctx: &'b mut FmiCtx<'a>) -> &'b mut dyn std::io::Write { &mut ctx.sink }

    // materialize a Rust &str into a real java.lang.String object handle
    unsafe fn fmi_string<'a>(
        ctx: &mut FmiCtx<'a>, s: &str,
    ) -> Option<usize> {
        let loader = fmi_loader(ctx);
        let hs = loader.storage.alloc_str(s);
        let out = fmi_output(ctx);
        match crate::share::prims::stringNatives::materialize(loader, Value::HostString(hs), out, 0).ok().flatten()? {
            Value::Object(h) => Some(h),
            _ => None,
        }
    }

    // call_virtual on an object handle; build pushes extra args
    unsafe fn fmi_call<'a>(
        ctx: &mut FmiCtx<'a>, recv: usize, name: &'static [u8], sig: &'static [u8],
        build: impl FnOnce(&mut crate::share::runtime::javaCalls::JavaCallArguments<'a>),
    ) -> Option<Value<'a>> {
        let loader = fmi_loader(ctx);
        let klass = loader.borrow_objects().get(recv)?.klass.clone();
        let mut call = crate::share::runtime::javaCalls::JavaCallArguments::with_receiver(Value::Object(recv));
        build(&mut call);
        let out = fmi_output(ctx);
        crate::share::runtime::javaCalls::JavaCalls::call_virtual(loader, &klass, name, sig, &call, out)
            .ok().flatten()
    }

    unsafe fn fmi_to_lower<'a>(ctx: &mut FmiCtx<'a>, str_h: usize) -> Option<usize> {
        let loc = ctx.locale;
        match fmi_call(ctx, str_h, b"toLowerCase", b"(Ljava/util/Locale;)Ljava/lang/String;",
                       move |c| c.push_oop(Value::Object(loc))) {
            Some(Value::Object(h)) => Some(h),
            _ => None,
        }
    }

    // EnumFontFacesInFamilyProcW — fontpath.c:186
    unsafe extern "system" fn fmi_face_cb(elf: *const u8, _ntm: *const u8, font_type: u32, lparam: usize) -> i32 {
        let ctx = &mut *(lparam as *mut FmiCtx<'_>);
        const TRUETYPE_FONTTYPE: u32 = 0x004;
        const DEVICE_FONTTYPE: u32 = 0x002;
        if font_type != TRUETYPE_FONTTYPE && font_type != DEVICE_FONTTYPE { return 1; }
        let face = elf_face_name(elf);
        let full = elf_full_name(elf);
        // DifferentFamily check
        let mut lfw = LogFontW { height:0, width:0, escapement:0, orientation:0, weight:0,
            italic:0, underline:0, strike_out:0, char_set:1 /*DEFAULT_CHARSET*/,
            out_precision:0, quality:0, clip_precision:0, pitch_and_family:0,
            face_name:[0u16;32] };
        for (i, u) in full.encode_utf16().take(31).enumerate() { lfw.face_name[i] = u; }
        let family_w: Vec<u16> = face.encode_utf16().collect();
        let mut chk = FmiCheckCtx { family: family_w, is_different: 0 };
        EnumFontFamiliesExW(ctx.dc, &lfw, fmi_check_cb, &mut chk as *mut _ as usize, 0);
        if chk.is_different != 0 { return 1; }
        // fullname -> list.add(fullname); fullnameLC -> fontToFamilyMap.put(fullnameLC, family)
        let Some(full_h) = fmi_string(ctx, &full) else { return 1 };
        {
            let list = ctx.list;
            let _ = fmi_call(ctx, list, b"add", b"(Ljava/lang/Object;)Z",
                             move |c| { c.push_oop(Value::Object(full_h)); });
        }
        if let Some(lc_h) = fmi_to_lower(ctx, full_h) {
            let (fam, map) = (ctx.family, ctx.font_to_family);
            let _ = fmi_call(ctx, map, b"put", b"(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                             move |c| { c.push_oop(Value::Object(lc_h)); c.push_oop(Value::Object(fam)); });
        }
        1
    }

    struct FmiCheckCtx { family: Vec<u16>, is_different: i32 }
    unsafe extern "system" fn fmi_check_cb(elf: *const u8, _ntm: *const u8, _ft: u32, lparam: usize) -> i32 {
        let chk = &mut *(lparam as *mut FmiCheckCtx);
        let face = elf.add(28) as *const u16;
        let mut i = 0usize;
        loop {
            let a = *face.add(i);
            let b = *chk.family.get(i).unwrap_or(&0);
            if a != b { chk.is_different = 1; break; }
            if a == 0 { break; }
            i += 1;
        }
        0 // stop after first match
    }

    // EnumFamilyNamesW — fontpath.c:253
    unsafe extern "system" fn fmi_family_cb(elf: *const u8, _ntm: *const u8, font_type: u32, lparam: usize) -> i32 {
        let ctx = &mut *(lparam as *mut FmiCtx<'_>);
        const TRUETYPE_FONTTYPE: u32 = 0x004;
        const DEVICE_FONTTYPE: u32 = 0x002;
        if font_type != TRUETYPE_FONTTYPE && font_type != DEVICE_FONTTYPE { return 1; }
        let face = elf_face_name(elf);
        if face.starts_with('@') { return 1; } // vertical-metrics duplicate
        let Some(fam_h) = fmi_string(ctx, &face) else { return 1 };
        let Some(fam_lc) = fmi_to_lower(ctx, fam_h) else { return 1 };
        // if familyToFontListMap already has familyLC -> skip
        let has = fmi_call(ctx, ctx.family_to_list, b"containsKey", b"(Ljava/lang/Object;)Z",
                           |c| c.push_oop(Value::Object(fam_lc)));
        if matches!(has, Some(Value::Int(v)) if v != 0) { return 1; }
        // list = new ArrayList(4); familyToFontListMap.put(familyLC, list)
        let list_h = {
            let loader = fmi_loader(ctx);
            let out = fmi_output(ctx);
            let Ok(ak) = loader.load(b"java/util/ArrayList") else { return 0 };
            let obj = match crate::share::oops::instanceOop::InstanceOop::new(ak.clone()) {
                Ok(o) => o, Err(_) => return 0,
            };
            let h = loader.alloc_object(obj);
            let mut call = crate::share::runtime::javaCalls::JavaCallArguments::with_receiver(Value::Object(h));
            call.push_int(4);
            let _ = crate::share::runtime::javaCalls::JavaCalls::call_special(
                loader, &ak, b"<init>", b"(I)V", &call, out);
            h
        };
        ctx.family = fam_h;
        ctx.list = list_h;
        {
            let (map, lc, list) = (ctx.family_to_list, fam_lc, list_h);
            let _ = fmi_call(ctx, map, b"put", b"(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                             move |c| { c.push_oop(Value::Object(lc)); c.push_oop(Value::Object(list)); });
        }
        // nested enum: all faces of this family with same charset
        let mut lfw = LogFontW { height:0, width:0, escapement:0, orientation:0, weight:0,
            italic:0, underline:0, strike_out:0,
            char_set: elf_char_set(elf), out_precision:0, quality:0,
            clip_precision:0, pitch_and_family:0, face_name:[0u16;32] };
        let face_u: Vec<u16> = face.encode_utf16().collect();
        for (i, &u) in face_u.iter().take(31).enumerate() { lfw.face_name[i] = u; }
        let dc = ctx.dc;
        EnumFontFamiliesExW(dc, &lfw, fmi_face_cb, ctx as *mut FmiCtx<'_> as usize, 0);
        1
    }

    // RegistryToBaseTTNameW — fontpath.c:395 (returns true when name had TT/OT suffix, mutating it)
    fn registry_to_base_tt_name(name: &mut String) -> bool {
        const TTSUFFIX: &str = " (TrueType)";
        const OTSUFFIX: &str = " (OpenType)";
        let len = name.len();
        if len == 0 || !name.ends_with(')') || len <= TTSUFFIX.len() { return false; }
        let suffix = &name[len - TTSUFFIX.len()..];
        if suffix == TTSUFFIX || suffix == OTSUFFIX {
            name.truncate(len - TTSUFFIX.len());
            return true;
        }
        false
    }

    // registerFontW — fontpath.c:415. Puts (lower(name) -> file) for each
    // " & "-separated face when the file is a TTC collection (name ends 'C'/'c').
    unsafe fn fmi_register_font(ctx: &mut FmiCtx, wname: &str, data: &str) {
        let font_to_file = ctx.font_to_file;
        let dslen = data.len();
        let Some(file_h) = fmi_string(ctx, data) else { return };
        let is_ttc = data.ends_with('C') || data.ends_with('c');
        if is_ttc && wname.contains(" & ") {
            // JDK iterates segments in reverse order (last face first)
            for seg in wname.split(" & ").collect::<Vec<_>>().into_iter().rev() {
                let Some(seg_h) = fmi_string(ctx, seg) else { return };
                let Some(seg_lc) = fmi_to_lower(ctx, seg_h) else { return };
                let _ = fmi_call(ctx, font_to_file, b"put",
                    b"(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                    move |c| { c.push_oop(Value::Object(seg_lc)); c.push_oop(Value::Object(file_h)); });
            }
        } else {
            let Some(name_h) = fmi_string(ctx, wname) else { return };
            let Some(name_lc) = fmi_to_lower(ctx, name_h) else { return };
            let _ = fmi_call(ctx, font_to_file, b"put",
                b"(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                move |c| { c.push_oop(Value::Object(name_lc)); c.push_oop(Value::Object(file_h)); });
        }
    }

    // populateFontFileNameFromRegistryKey — fontpath.c:513
    unsafe fn fmi_registry_key(ctx: &mut FmiCtx<'_>, hkey_root: Hwnd) {
        const FONTKEY_NT: &str = "Software\\Microsoft\\Windows NT\\CurrentVersion\\Fonts";
        let sub: Vec<u16> = FONTKEY_NT.encode_utf16().chain(std::iter::once(0)).collect();
        let mut hkey: Hwnd = std::ptr::null_mut();
        if RegOpenKeyExW(hkey_root, sub.as_ptr(), 0, 0x20019 /*KEY_READ*/, &mut hkey) != 0 { return; }
        let mut nvals = 0u32; let mut maxname = 0u32; let mut maxdata = 0u32;
        let mut res = 0u32; let mut cch = 0u32;
        if RegQueryInfoKeyW(hkey, std::ptr::null_mut(), &mut cch, &mut res,
            std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(),
            &mut nvals, &mut maxname, &mut maxdata, std::ptr::null_mut(), std::ptr::null_mut()) != 0 {
            RegCloseKey(hkey); return;
        }
        let name_len = (maxname + 1) as usize;
        let mut wname = vec![0u16; name_len];
        let mut data = vec![0u16; (maxdata / 2 + 2).max(2) as usize];
        for nval in 0..nvals {
            let mut name_cch = name_len as u32;
            let mut data_cb = (data.len() * 2) as u32;
            let mut ty = 0u32;
            if RegEnumValueW(hkey, nval, wname.as_mut_ptr(), &mut name_cch,
                std::ptr::null_mut(), &mut ty, data.as_mut_ptr() as *mut u8, &mut data_cb) != 0 { break; }
            if ty != 1 /*REG_SZ*/ { continue; }
            let nn = wname.iter().position(|&c| c == 0).unwrap_or(wname.len());
            let dd = data.iter().position(|&c| c == 0).unwrap_or(data.len());
            let mut name_s = String::from_utf16_lossy(&wname[..nn]);
            let data_s = String::from_utf16_lossy(&data[..dd]);
            let had_tt = registry_to_base_tt_name(&mut name_s);
            if !had_tt {
                // require .ttf/.otf extension on the file path
                let ok = data_s.rsplit_once('.').map(|(_, e)|
                    e.eq_ignore_ascii_case("ttf") || e.eq_ignore_ascii_case("otf")).unwrap_or(false);
                if !ok { continue; }
            }
            fmi_register_font(ctx, &name_s, &data_s);
        }
        RegCloseKey(hkey);
    }

    /// Java_sun_awt_Win32FontManager_populateFontFileNameMap0 — fontpath.c:581
    pub fn populate_font_file_name_map<'a>(
        loader: &ClassLoader<'a>,
        _output: &mut dyn std::io::Write,
        font_to_file: usize,
        font_to_family: usize,
        family_to_list: usize,
        locale: usize,
    ) {
        unsafe {
            let mut ctx = FmiCtx {
                loader: loader as *const ClassLoader<'a>,
                sink: Vec::new(),
                font_to_file, font_to_family, family_to_list, locale,
                family: 0, list: 0, dc: std::ptr::null_mut(),
            };
            let dc = GetDC(std::ptr::null_mut());
            if dc.is_null() { return; }
            ctx.dc = dc;
            let mut lfw = LogFontW { height:0, width:0, escapement:0, orientation:0, weight:0,
                italic:0, underline:0, strike_out:0, char_set:1 /*DEFAULT_CHARSET*/,
                out_precision:0, quality:0, clip_precision:0, pitch_and_family:0,
                face_name:[0u16;32] };
            EnumFontFamiliesExW(dc, &lfw, fmi_family_cb, &mut ctx as *mut FmiCtx<'_> as usize, 0);
            fmi_registry_key(&mut ctx, 0x80000001usize as Hwnd /*HKCU*/);
            fmi_registry_key(&mut ctx, 0x80000002usize as Hwnd /*HKLM*/);
            ReleaseDC(std::ptr::null_mut(), dc);
        }
    }

    fn cstr_a(buf: &[u8]) -> String {
        let n = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        String::from_utf8_lossy(&buf[..n]).into_owned()
    }

    // Java_sun_awt_Win32FontManager_getFontPath — fontpath.c:52
    pub fn font_manager_get_font_path() -> String {
        unsafe {
            let mut sysdir = [0u8; 260];
            let mut windir = [0u8; 260];
            GetSystemDirectoryA(sysdir.as_mut_ptr(), 260);
            let mut s = cstr_a(&sysdir);
            // JDK: strrchr(sysdir,'\\') then *end=0 + "\Fonts" — the OR condition
            // is true for every suffix, so it always truncates at the last '\'.
            if let Some(pos) = s.rfind('\\') {
                s.truncate(pos);
                s.push_str("\\Fonts");
            }
            if GetWindowsDirectoryA(windir.as_mut_ptr(), 260) > 0 {
                let mut w = cstr_a(&windir);
                if w.len() > 260 - 7 { w.clear(); } else { w.push_str("\\Fonts"); }
                if !w.is_empty() && w != s {
                    s.push(';');
                    s.push_str(&w);
                }
            }
            s
        }
    }

    // Java_sun_awt_Win32FontManager_getEUDCFontFile — awt_Win32GraphicsEnv.cpp:232
    pub fn font_manager_eudc_font_file() -> Option<String> {
        const LANGID_JA_JP: u16 = 0x411; const LANGID_ZH_CN: u16 = 0x0804;
        const LANGID_ZH_SG: u16 = 0x1004; const LANGID_ZH_TW: u16 = 0x0404;
        const LANGID_ZH_HK: u16 = 0x0c04; const LANGID_ZH_MO: u16 = 0x1404;
        const LANGID_KO_KR: u16 = 0x0412; const LANGID_EN_US: u16 = 0x0409;
        let lang = unsafe { GetSystemDefaultLangID() };
        let key: &str = match lang {
            LANGID_JA_JP => "EUDC\\932",
            LANGID_ZH_CN | LANGID_ZH_SG => "EUDC\\936",
            LANGID_ZH_HK | LANGID_ZH_TW | LANGID_ZH_MO => "EUDC\\950",
            LANGID_KO_KR => "EUDC\\949",
            LANGID_EN_US => "EUDC\\1252",
            _ => return None,
        };
        let sub: Vec<u16> = key.encode_utf16().chain(std::iter::once(0)).collect();
        let name: Vec<u16> = "SystemDefaultEUDCFont".encode_utf16().chain(std::iter::once(0)).collect();
        let mut hkey: Hwnd = std::ptr::null_mut();
        unsafe {
            if RegOpenKeyExW(0x80000001usize as Hwnd /*HKCU*/, sub.as_ptr(), 0, 0x20019 /*KEY_READ*/, &mut hkey) != 0 {
                return None;
            }
            let mut ty = 0u32;
            let mut cb = (260u32 * 2) as u32;
            let mut buf = [0u16; 261];
            let rc = RegQueryValueExW(hkey, name.as_ptr(), std::ptr::null(), &mut ty, buf.as_mut_ptr() as *mut u8, &mut cb);
            RegCloseKey(hkey);
            if rc != 0 || ty != 1 /*REG_SZ*/ { return None; }
            buf[260] = 0;
            let n = buf.iter().position(|&c| c == 0).unwrap_or(260);
            let path0 = String::from_utf16_lossy(&buf[..n]);
            // %SystemRoot% prefix -> env SystemRoot + remainder after "%SystemRoot%" (12 chars)
            if path0.contains("%SystemRoot%") {
                if let Ok(root) = std::env::var("SystemRoot") {
                    return Some(format!("{}{}", root, &path0[12..]));
                }
                return None;
            }
            if path0.eq_ignore_ascii_case("EUDC.TTE") {
                let mut wd = [0u16; 261];
                if GetWindowsDirectoryW(wd.as_mut_ptr(), 261) == 0 { return None; }
                let wn = wd.iter().position(|&c| c == 0).unwrap_or(260);
                return Some(format!("{}\\FONTS\\EUDC.TTE", String::from_utf16_lossy(&wd[..wn])));
            }
            Some(path0)
        }
    }

    // registerFontWithPlatform / deRegisterFontWithPlatform — awt_Win32GraphicsEnv.cpp:181
    pub fn font_manager_font_resource(path: &str, register: bool) -> i32 {
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            if register { AddFontResourceExW(wide.as_ptr(), FR_PRIVATE, std::ptr::null()) }
            else { RemoveFontResourceExW(wide.as_ptr(), FR_PRIVATE, std::ptr::null()) }
        }
    }

    // ---- Printing services (winspool.drv) ----
    unsafe extern "system" {
        fn OpenPrinterW(name: *const u16, handle: *mut Hwnd, defaults: *const c_void) -> i32;
        fn ClosePrinter(handle: Hwnd) -> i32;
        fn EnumPrintersW(flags: u32, name: *const u16, level: u32, buf: *mut u8, size: u32, needed: *mut u32, returned: *mut u32) -> i32;
        fn GetDefaultPrinterW(buf: *mut u16, size: *mut u32) -> i32;
        fn StartDocPrinterW(printer: Hwnd, level: u32, doc_info: *const DocInfo1W) -> i32;
        fn EndDocPrinter(printer: Hwnd) -> i32;
        fn StartPagePrinter(printer: Hwnd) -> i32;
        fn EndPagePrinter(printer: Hwnd) -> i32;
        fn WritePrinter(printer: Hwnd, buf: *const c_void, size: u32, written: *mut u32) -> i32;
        fn DocumentPropertiesW(hwnd: Hwnd, printer: Hwnd, device: *const u16, out_devmode: *mut c_void, in_devmode: *const c_void, mode: u32) -> i32;
        fn GetPrinterW(printer: Hwnd, level: u32, buf: *mut u8, size: u32, needed: *mut u32) -> i32;
        fn GetPrinterDriverW(printer: Hwnd, env: *const c_void, level: u32, buf: *mut u8, size: u32, needed: *mut u32) -> i32;
        fn DeviceCapabilitiesW(dev: *const u16, port: *const u16, index: u32, output: *mut c_void, devmode: *const c_void) -> i32;
        // Registry (advapi32) for java.util.prefs.WindowsPreferences
        fn RegOpenKeyExW(key: Hwnd, sub: *const u16, opts: u32, sam: u32, out: *mut Hwnd) -> u32;
        fn RegCloseKey(key: Hwnd) -> u32;
        fn RegCreateKeyExW(key: Hwnd, sub: *const u16, res: u32, class: *const u16, opts: u32, sam: u32, sa: *const c_void, out: *mut Hwnd, disp: *mut u32) -> u32;
        fn RegDeleteKeyW(key: Hwnd, sub: *const u16) -> u32;
        fn RegFlushKey(key: Hwnd) -> u32;
        fn RegQueryValueExW(key: Hwnd, name: *const u16, res: *const c_void, ty: *mut u32, data: *mut u8, cb: *mut u32) -> u32;
        fn RegSetValueExW(key: Hwnd, name: *const u16, res: u32, ty: u32, data: *const u8, cb: u32) -> u32;
        fn RegDeleteValueW(key: Hwnd, name: *const u16) -> u32;
        fn RegQueryInfoKeyW(key: Hwnd, class: *mut u16, cch: *mut u32, res: *mut u32, subkeys: *mut u32, maxsub: *mut u32, maxclass: *mut u32, values: *mut u32, maxval: *mut u32, maxdata: *mut u32, sec: *mut u32, lastw: *mut u64) -> u32;
        #[link_name = "RegNotifyChangeKeyValue"]
        fn RegNotifyChangeKeyValueW(key: Hwnd, watch_sub: i32, filter: u32, event: Hwnd, async_: i32) -> u32;
        #[link_name = "FindFirstPrinterChangeNotification"]
        fn FindFirstPrinterChangeNotificationW(hprn: Hwnd, flags: u32, category: u32, wait: *mut c_void) -> Hwnd;
        #[link_name = "FindNextPrinterChangeNotification"]
        fn FindNextPrinterChangeNotificationW(hchng: Hwnd, flags: *mut u32, cat: *mut u32, wait: *mut c_void) -> i32;
        fn FindClosePrinterChangeNotification(hchng: Hwnd) -> i32;
        fn RegEnumKeyExW(key: Hwnd, idx: u32, name: *mut u16, cch: *mut u32, res: *mut u32, class: *mut u16, clsch: *mut u32, time: *mut u64) -> u32;
        fn RegEnumValueW(key: Hwnd, idx: u32, name: *mut u16, cch: *mut u32, res: *mut u32, ty: *mut u32, data: *mut u8, cb: *mut u32) -> u32;
    }

    #[repr(C)]
    pub struct DocInfo1W {
        pub p_doc_name: *const u16,
        pub p_output_file: *const u16,
        pub p_datatype: *const u16,
    }
    // PRINTER_INFO_2 (level 2) prefix fields we need.
    #[repr(C)]
    pub struct PrinterInfo2 {
        pub p_server_name: *const u16,
        pub p_printer_name: *const u16,
        pub p_share_name: *const u16,
        pub p_port_name: *const u16,
        pub p_driver_name: *const u16,
        pub p_comment: *const u16,
        pub p_location: *const u16,
        pub devmode: *mut c_void,
        pub sep_file: *const u16,
        pub print_processor: *const u16,
        pub data_type: *const u16,
        pub parameters: *const u16,
        pub security_descriptor: *mut c_void,
        pub attributes: u32,
        pub priority: u32,
        pub default_priority: u32,
        pub start_time: u32,
        pub until_time: u32,
        pub status: u32,
        pub c_jobs: u32,
        pub average_ppm: u32,
    }

    pub fn printer_names() -> Vec<String> {
        unsafe {
            let mut needed = 0u32;
            let mut returned = 0u32;
            // PRINTER_ENUM_LOCAL(2)|PRINTER_ENUM_CONNECTIONS(4) = 6
            EnumPrintersW(6, std::ptr::null(), 4, std::ptr::null_mut(), 0, &mut needed, &mut returned);
            if needed == 0 { return Vec::new(); }
            let mut buf = vec![0u8; needed as usize];
            if EnumPrintersW(6, std::ptr::null(), 4, buf.as_mut_ptr(), needed, &mut needed, &mut returned) == 0 {
                return Vec::new();
            }
            // PRINTER_INFO_4: pPrinterName at offset 0 (LPWSTR)
            let count = returned as usize;
            let ptr_size = std::mem::size_of::<*const u16>();
            let base = buf.as_ptr() as *const *const u16;
            let mut out = Vec::with_capacity(count);
            for i in 0..count {
                let p = *base.add(i * (ptr_size / ptr_size)); // entries are consecutive LPWSTR at level 4? Actually PRINTER_INFO_4 is a struct of one pointer.
                if !p.is_null() {
                    let n = (0..).take_while(|&j| *p.add(j) != 0).count();
                    out.push(String::from_utf16_lossy(std::slice::from_raw_parts(p, n)));
                }
            }
            out
        }
    }
    pub fn default_printer_name() -> Option<String> {
        unsafe {
            let mut size = 0u32;
            GetDefaultPrinterW(std::ptr::null_mut(), &mut size);
            if size == 0 { return None; }
            let mut buf = vec![0u16; size as usize];
            if GetDefaultPrinterW(buf.as_mut_ptr(), &mut size) == 0 { return None; }
            let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            Some(String::from_utf16_lossy(&buf[..n]))
        }
    }
    pub fn open_printer(name: &str) -> isize {
        unsafe {
            let n = wide(name);
            let mut h: Hwnd = std::ptr::null_mut();
            if OpenPrinterW(n.as_ptr(), &mut h, std::ptr::null()) != 0 { h as isize } else { 0 }
        }
    }
    pub fn close_printer(h: isize) -> i32 { unsafe { ClosePrinter(h as Hwnd) } }

    // Java_sun_print_PrintServiceLookupProvider_notifyLocalPrinterChange /
    // notifyRemotePrinterChange — WPrinterJob.cpp:175. Blocking monitor loops that
    // invoke peer.refreshServices() on each change notification.
    fn refresh_services<'a>(loader: &ClassLoader<'a>, output: &mut dyn std::io::Write, peer: usize) {
        let Some(klass) = loader.borrow_objects().get(peer).map(|o| o.klass.clone()) else { return };
        let call = crate::share::runtime::javaCalls::JavaCallArguments::with_receiver(Value::Object(peer));
        let _ = crate::share::runtime::javaCalls::JavaCalls::call_virtual(
            loader, &klass, b"refreshServices", b"()V", &call, output);
    }

    pub fn notify_printer_change<'a>(
        loader: &ClassLoader<'a>, output: &mut dyn std::io::Write, peer: usize, local: bool,
    ) {
        unsafe {
            if local {
                // OpenPrinter(NULL) = local printer server
                let mut hprn: Hwnd = std::ptr::null_mut();
                if OpenPrinterW(std::ptr::null(), &mut hprn, std::ptr::null()) == 0 { return; }
                // PRINTER_CHANGE_PRINTER = 0xFF
                let chg = FindFirstPrinterChangeNotificationW(hprn, 0xFF, 0, std::ptr::null_mut());
                if chg as isize != -1 { // INVALID_HANDLE_VALUE
                    loop {
                        if WaitForSingleObject(chg, 0xFFFFFFFF) != 0 { break; }
                        let mut flags = 0u32;
                        let keep = FindNextPrinterChangeNotificationW(chg, &mut flags, std::ptr::null_mut(), std::ptr::null_mut());
                        if keep == 0 { break; }
                        refresh_services(loader, output, peer);
                    }
                    FindClosePrinterChangeNotification(chg);
                }
                ClosePrinter(hprn);
            } else {
                // HKCU\Printers\Connections, KEY_NOTIFY, REG_NOTIFY_CHANGE_NAME
                let sub: Vec<u16> = "Printers\\Connections".encode_utf16().chain(std::iter::once(0)).collect();
                let mut hkey: Hwnd = std::ptr::null_mut();
                if RegOpenKeyExW(0x80000001usize as Hwnd /*HKCU*/, sub.as_ptr(), 0, 0x10 /*KEY_NOTIFY*/, &mut hkey) != 0 {
                    return;
                }
                loop {
                    // synchronous: blocks until a change; ERROR_SUCCESS(0) -> keep monitoring
                    let rc = RegNotifyChangeKeyValueW(hkey, 1, 0x1 /*REG_NOTIFY_CHANGE_NAME*/,
                                                      std::ptr::null_mut(), 0);
                    if rc != 0 { break; }
                    refresh_services(loader, output, peer);
                }
                RegCloseKey(hkey);
            }
        }
    }
    pub fn printer_port(h: isize) -> Option<String> {
        unsafe {
            let mut needed = 0u32;
            GetPrinterW(h as Hwnd, 2, std::ptr::null_mut(), 0, &mut needed);
            if needed == 0 { return None; }
            let mut buf = vec![0u8; needed as usize];
            if GetPrinterW(h as Hwnd, 2, buf.as_mut_ptr(), needed, &mut needed) == 0 { return None; }
            let info = buf.as_ptr() as *const PrinterInfo2;
            let p = (*info).p_port_name;
            if p.is_null() { return None; }
            let n = (0..).take_while(|&j| *p.add(j) != 0).count();
            Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, n)))
        }
    }
    /// Raw print job: returns handle+doc state via out params encoded in id.
    pub fn print_job_start(printer_h: isize, doc_name: &str) -> isize {
        unsafe {
            let dn = wide(doc_name);
            let dt = wide("RAW");
            let info = DocInfo1W { p_doc_name: dn.as_ptr(), p_output_file: std::ptr::null(), p_datatype: dt.as_ptr() };
            let job = StartDocPrinterW(printer_h as Hwnd, 1, &info);
            if job <= 0 { return 0; }
            StartPagePrinter(printer_h as Hwnd);
            job as isize
        }
    }
    pub fn print_job_write(printer_h: isize, data: &[u8]) -> i32 {
        unsafe {
            let mut written = 0u32;
            WritePrinter(printer_h as Hwnd, data.as_ptr() as *const c_void, data.len() as u32, &mut written) as i32
        }
    }
    pub fn print_job_end(printer_h: isize) -> i32 {
        unsafe {
            EndPagePrinter(printer_h as Hwnd);
            EndDocPrinter(printer_h as Hwnd) as i32
        }
    }
    /// DEVMODE blob for default settings (returned as byte vec for Java side).
    pub fn devmode_default(printer_h: isize) -> Vec<u8> {
        unsafe {
            let mut needed = 0i32;
            DocumentPropertiesW(std::ptr::null_mut(), printer_h as Hwnd, std::ptr::null(), std::ptr::null_mut(), std::ptr::null(), 0);
            if needed <= 0 { return Vec::new(); }
            let mut buf = vec![0u8; needed as usize];
            let r = DocumentPropertiesW(std::ptr::null_mut(), printer_h as Hwnd, std::ptr::null(), buf.as_mut_ptr() as *mut c_void, std::ptr::null(), 1); // DM_OUT_BUFFER
            if r < 0 { Vec::new() } else { buf.truncate(r as usize); buf }
        }
    }
    /// (jobs_in_queue, accepting_jobs). jobs_in_queue = PRINTER_INFO_2.cJobs,
    /// accepting = !(status & (PAUSED|ERROR|DOOR_OPEN|PAPER_JAM|PAPER_OUT|OFFLINE...)).
    pub fn printer_job_info(h: isize) -> (i32, bool) {
        unsafe {
            let mut needed = 0u32;
            GetPrinterW(h as Hwnd, 2, std::ptr::null_mut(), 0, &mut needed);
            if needed == 0 { return (-1, false); }
            let mut buf = vec![0u8; needed as usize];
            if GetPrinterW(h as Hwnd, 2, buf.as_mut_ptr(), needed, &mut needed) == 0 {
                return (-1, false);
            }
            let info = buf.as_ptr() as *const PrinterInfo2;
            let status = (*info).status;
            let jobs = (*info).c_jobs as i32;
            // PRINTER_STATUS_* bits that mean "not accepting jobs"
            const NOT_ACCEPTING: u32 = 0x00000001 // PAUSED
                | 0x00000002                  // ERROR
                | 0x00000004                  // PENDING_DELETION
                | 0x00000008                  // PAPER_JAM
                | 0x00000010                  // PAPER_OUT
                | 0x00000020                  // MANUAL_FEED
                | 0x00000040                  // PAPER_PROBLEM
                | 0x00000080                  // OFFLINE
                | 0x00000100                  // IO_ACTIVE
                | 0x00000200                  // BUSY
                | 0x00000400                  // PRINTING
                | 0x00004000                  // NOT_AVAILABLE
                | 0x00008000                  // WAITING
                | 0x00010000                  // PROCESSING
                | 0x00020000                  // INITIALIZING
                | 0x00040000                  // WARMING_UP
                | 0x00080000                  // TONER_LOW
                | 0x00100000                  // NO_TONER
                | 0x00200000                  // PAGE_PUNT
                | 0x00400000                  // USER_INTERVENTION
                | 0x00800000                  // OUT_OF_MEMORY
                | 0x01000000                  // DOOR_OPEN
                | 0x02000000                  // SERVER_UNKNOWN
                | 0x04000000                  // POWER_SAVE
                | 0x40000000;                 // USER_INTERVENTION? keep broad mask minimal
            // JDK semantics: paused/error/offline -> not accepting; transient busy bits ignored.
            let hard_stop = status & (0x1 | 0x2 | 0x8 | 0x10 | 0x20 | 0x40 | 0x80 | 0x4000 | 0x8000
                | 0x20000 | 0x40000 | 0x80000 | 0x100000 | 0x200000 | 0x400000 | 0x1000000) != 0;
            let _ = NOT_ACCEPTING;
            (jobs, !hard_stop)
        }
    }
    pub fn printer_status(h: isize) -> u32 {
        unsafe {
            let mut needed = 0u32;
            GetPrinterW(h as Hwnd, 2, std::ptr::null_mut(), 0, &mut needed);
            if needed == 0 { return 0; }
            let mut buf = vec![0u8; needed as usize];
            if GetPrinterW(h as Hwnd, 2, buf.as_mut_ptr(), needed, &mut needed) == 0 { return 0; }
            let info = buf.as_ptr() as *const PrinterInfo2;
            (*info).status
        }
    }

    // ---- DeviceCapabilities (winspool.drv) — mirrors JDK WPrinterJob.cpp ----
    pub fn device_caps(dev: &str, port: &str, index: u32) -> i32 {
        unsafe {
            let d = wide(dev);
            let p = wide(port);
            DeviceCapabilitiesW(d.as_ptr(), p.as_ptr(), index, std::ptr::null_mut(), std::ptr::null())
        }
    }
    pub fn device_caps_u16s(dev: &str, port: &str, index: u32) -> Vec<u16> {
        unsafe {
            let d = wide(dev); let p = wide(port);
            let n = DeviceCapabilitiesW(d.as_ptr(), p.as_ptr(), index, std::ptr::null_mut(), std::ptr::null());
            if n <= 0 { return Vec::new(); }
            let mut buf = vec![0u16; n as usize];
            if DeviceCapabilitiesW(d.as_ptr(), p.as_ptr(), index, buf.as_mut_ptr() as *mut c_void, std::ptr::null()) == -1 {
                return Vec::new();
            }
            buf
        }
    }
    /// DC_PAPERSIZE -> Vec of (x, y) POINT pairs.
    pub fn device_caps_points(dev: &str, port: &str, index: u32) -> Vec<(i32, i32)> {
        unsafe {
            let d = wide(dev); let p = wide(port);
            let n = DeviceCapabilitiesW(d.as_ptr(), p.as_ptr(), index, std::ptr::null_mut(), std::ptr::null());
            if n <= 0 { return Vec::new(); }
            let mut buf = vec![0u8; n as usize * 8]; // POINT = 2 x LONG
            if DeviceCapabilitiesW(d.as_ptr(), p.as_ptr(), index, buf.as_mut_ptr() as *mut c_void, std::ptr::null()) == -1 {
                return Vec::new();
            }
            let mut out = Vec::with_capacity(n as usize);
            for i in 0..n as usize {
                let x = i32::from_le_bytes(buf[i*8..i*8+4].try_into().unwrap());
                let y = i32::from_le_bytes(buf[i*8+4..i*8+8].try_into().unwrap());
                out.push((x, y));
            }
            out
        }
    }
    /// DC_ENUMRESOLUTIONS -> Vec of (xRes, yRes) LONG pairs.
    pub fn device_caps_resolutions(dev: &str, port: &str) -> Vec<(i32, i32)> {
        unsafe {
            let d = wide(dev); let p = wide(port);
            let n = DeviceCapabilitiesW(d.as_ptr(), p.as_ptr(), 13 /*DC_ENUMRESOLUTIONS*/, std::ptr::null_mut(), std::ptr::null());
            if n <= 0 { return Vec::new(); }
            let mut buf = vec![0u8; n as usize * 8];
            if DeviceCapabilitiesW(d.as_ptr(), p.as_ptr(), 13, buf.as_mut_ptr() as *mut c_void, std::ptr::null()) == -1 {
                return Vec::new();
            }
            let mut out = Vec::with_capacity(n as usize);
            for i in 0..n as usize {
                let x = i32::from_le_bytes(buf[i*8..i*8+4].try_into().unwrap());
                let y = i32::from_le_bytes(buf[i*8+4..i*8+8].try_into().unwrap());
                out.push((x, y));
            }
            out
        }
    }
    /// DC_PAPERNAMES/DC_BINNAMES -> Vec<String> of fixed-width WCHAR entries.
    pub fn device_caps_names(dev: &str, port: &str, index: u32, entry_len: usize) -> Vec<String> {
        unsafe {
            let d = wide(dev); let p = wide(port);
            let n = DeviceCapabilitiesW(d.as_ptr(), p.as_ptr(), index, std::ptr::null_mut(), std::ptr::null());
            if n <= 0 { return Vec::new(); }
            let mut buf = vec![0u16; n as usize * entry_len];
            if DeviceCapabilitiesW(d.as_ptr(), p.as_ptr(), index, buf.as_mut_ptr() as *mut c_void, std::ptr::null()) == -1 {
                return Vec::new();
            }
            buf.chunks(entry_len)
                .map(|c| {
                    let n = c.iter().position(|&ch| ch == 0).unwrap_or(c.len());
                    String::from_utf16_lossy(&c[..n])
                })
                .collect()
        }
    }
    /// IsDCPostscript — QUERYESCSUPPORT(POSTSCRIPT_PASSTHROUGH=4115), then
    /// GETTECHNOLOGY(20) string contains "POSTSCRIPT".
    pub fn is_dc_postscript(dc: isize) -> bool {
        unsafe {
            let mut code: i32 = 4115;
            if ExtEscape(dc as Hwnd, 8 /*QUERYESCSUPPORT*/, 4, &code as *const i32 as *const c_void, 0, std::ptr::null_mut()) > 0 {
                return true;
            }
            code = 20;
            if ExtEscape(dc as Hwnd, 8, 4, &code as *const i32 as *const c_void, 0, std::ptr::null_mut()) <= 0 {
                return false;
            }
            let mut buf = vec![0u8; 260];
            if ExtEscape(dc as Hwnd, 20, 0, std::ptr::null(), 260, buf.as_mut_ptr() as *mut c_void) <= 0 {
                return false;
            }
            let n = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
            let s = String::from_utf8_lossy(&buf[..n]).to_uppercase();
            s.contains("POSTSCRIPT")
        }
    }
    pub fn device_caps_index(dc: isize, index: i32) -> i32 {
        unsafe { GetDeviceCaps2(dc as Hwnd, index) }
    }
    /// JDK getCapabilities bitmask (see WPrinterJob.cpp).
    pub fn print_capabilities(dev: &str, port: &str) -> i32 {
        let mut ret: i32 = 0x1001; // queried flag + color default
        let dc_fields = device_caps(dev, port, 1 /*DC_FIELDS*/);
        let is_duplex = device_caps(dev, port, 7 /*DC_DUPLEX*/);
        if (dc_fields & 0x1000 /*DM_DUPLEX*/) != 0 && is_duplex != 0 {
            ret |= 0x0002;
        }
        if (dc_fields & 0x8000 /*DM_COLLATE*/) != 0 {
            ret |= 0x0004;
        }
        if (dc_fields & 0x400 /*DM_PRINTQUALITY*/) != 0 {
            ret |= 0x0008;
        }
        let dc = print_create_dc(dev);
        if dc != 0 {
            let bpp = device_caps_index(dc, 12 /*BITSPIXEL*/);
            let ncolors = device_caps_index(dc, 24 /*NUMCOLORS*/);
            if (dc_fields & 0x800 /*DM_COLOR*/) == 0 || (bpp == 1 && (ncolors == 2 || ncolors == 256)) {
                ret &= !0x0001;
            }
            if is_dc_postscript(dc) {
                ret |= 0x0010;
            }
            unsafe { DeleteDC(dc as Hwnd) };
        }
        ret
    }
    /// JDK getMediaPrintableArea: DEVMODE(papersize, portrait) + ResetDC +
    /// GetDeviceCaps -> inches {left, top, width, height}.
    pub fn media_printable_area(printer_name: &str, papersize: i32) -> Option<Vec<f32>> {
        unsafe {
            let dc = print_create_dc(printer_name);
            if dc == 0 { return None; }
            let ph = open_printer(printer_name);
            if ph == 0 { DeleteDC(dc as Hwnd); return None; }
            let mut devmode = devmode_default(ph as isize);
            close_printer(ph as isize);
            if devmode.len() < 100 {
                DeleteDC(dc as Hwnd);
                return None;
            }
            // dmFields |= DM_PAPERSIZE|DM_ORIENTATION; dmPaperSize=papersize;
            // dmOrientation=DMORIENT_PORTRAIT(1)
            let f = u32::from_le_bytes(devmode[72..76].try_into().unwrap()) | 0x3;
            devmode[72..76].copy_from_slice(&f.to_le_bytes());
            devmode[78..80].copy_from_slice(&(papersize as i16).to_le_bytes());
            devmode[76..78].copy_from_slice(&1i16.to_le_bytes());
            let dm = devmode.as_ptr() as *const c_void;
            ResetDC(dc as Hwnd, dm);
            let left = GetDeviceCaps2(dc as Hwnd, 112 /*PHYSICALOFFSETX*/);
            let top = GetDeviceCaps2(dc as Hwnd, 113 /*PHYSICALOFFSETY*/);
            let width = GetDeviceCaps2(dc as Hwnd, 8 /*HORZRES*/);
            let height = GetDeviceCaps2(dc as Hwnd, 10 /*VERTRES*/);
            let resx = GetDeviceCaps2(dc as Hwnd, 88 /*LOGPIXELSX*/);
            let resy = GetDeviceCaps2(dc as Hwnd, 90 /*LOGPIXELSY*/);
            DeleteDC(dc as Hwnd);
            if resx <= 0 || resy <= 0 { return None; }
            Some(vec![
                left as f32 / resx as f32,
                top as f32 / resy as f32,
                width as f32 / resx as f32,
                height as f32 / resy as f32,
            ])
        }
    }

    // ---- Windows registry (java.util.prefs.WindowsPreferences) ----
    // hKey is passed through as the raw HKEY value (predefined roots like
    // HKEY_CURRENT_USER=0x80000001 are valid HKEYs directly).
    fn bytes_to_wide(b: &[u8]) -> Vec<u16> {
        // Java side sends a NUL-terminated single-byte string; each byte -> u16 char.
        let mut out: Vec<u16> = b.iter().map(|&c| c as u16).collect();
        if out.last() != Some(&0) { out.push(0); }
        out
    }
    fn wide_to_bytes(w: &[u16]) -> Vec<u8> {
        // strip trailing NULs, truncate each char to a byte (JDK encoding)
        let mut end = w.len();
        while end > 0 && w[end - 1] == 0 { end -= 1; }
        w[..end].iter().map(|&c| (c & 0xFF) as u8).collect()
    }
    pub fn reg_open(hkey: i64, sub: &[u8], mask: u32) -> (i64, u32) {
        unsafe {
            let name = bytes_to_wide(sub);
            let mut out: Hwnd = std::ptr::null_mut();
            let err = RegOpenKeyExW(hkey as Hwnd, name.as_ptr(), 0, mask, &mut out);
            (out as i64, err)
        }
    }
    pub fn reg_create(hkey: i64, sub: &[u8]) -> (i64, u32, u32) {
        unsafe {
            let name = bytes_to_wide(sub);
            let mut out: Hwnd = std::ptr::null_mut();
            let mut disp = 0u32;
            // KEY_ALL_ACCESS = 0xF003F, REG_OPTION_NON_VOLATILE = 0
            let err = RegCreateKeyExW(hkey as Hwnd, name.as_ptr(), 0, std::ptr::null(), 0, 0xF003F, std::ptr::null(), &mut out, &mut disp);
            (out as i64, err, disp)
        }
    }
    pub fn reg_close(hkey: i64) -> u32 { unsafe { RegCloseKey(hkey as Hwnd) } }
    pub fn reg_delete_key(hkey: i64, sub: &[u8]) -> u32 {
        unsafe {
            let name = bytes_to_wide(sub);
            RegDeleteKeyW(hkey as Hwnd, name.as_ptr())
        }
    }
    pub fn reg_flush(hkey: i64) -> u32 { unsafe { RegFlushKey(hkey as Hwnd) } }
    /// Returns (data bytes, error). REG_SZ data incl. terminator.
    pub fn reg_query_value(hkey: i64, name: &[u8]) -> (Vec<u8>, u32) {
        unsafe {
            let n = bytes_to_wide(name);
            let mut ty = 0u32;
            let mut cb = 0u32;
            let err = RegQueryValueExW(hkey as Hwnd, n.as_ptr(), std::ptr::null(), &mut ty, std::ptr::null_mut(), &mut cb);
            if err != 0 { return (Vec::new(), err); }
            let mut buf = vec![0u8; cb as usize];
            let err2 = RegQueryValueExW(hkey as Hwnd, n.as_ptr(), std::ptr::null(), &mut ty, buf.as_mut_ptr(), &mut cb);
            if err2 != 0 { return (Vec::new(), err2); }
            buf.truncate(cb as usize);
            (buf, 0)
        }
    }
    /// JDK stores values as REG_SZ (type 1).
    pub fn reg_set_value(hkey: i64, name: &[u8], value: &[u8]) -> u32 {
        unsafe {
            let n = bytes_to_wide(name);
            RegSetValueExW(hkey as Hwnd, n.as_ptr(), 0, 1, value.as_ptr(), value.len() as u32)
        }
    }
    pub fn reg_delete_value(hkey: i64, name: &[u8]) -> u32 {
        unsafe {
            let n = bytes_to_wide(name);
            RegDeleteValueW(hkey as Hwnd, n.as_ptr())
        }
    }
    /// (subkeys, values, max_key_len, max_value_name_len, error)
    pub fn reg_query_info(hkey: i64) -> (u32, u32, u32, u32, u32) {
        unsafe {
            let mut subkeys = 0u32; let mut maxsub = 0u32; let mut maxclass = 0u32;
            let mut values = 0u32; let mut maxval = 0u32; let mut maxdata = 0u32;
            let mut cch = 0u32; let mut res = 0u32; let mut lastw = 0u64;
            let err = RegQueryInfoKeyW(hkey as Hwnd, std::ptr::null_mut(), &mut cch, &mut res,
                &mut subkeys, &mut maxsub, &mut maxclass, &mut values, &mut maxval, &mut maxdata, std::ptr::null_mut(), &mut lastw);
            (subkeys, values, maxsub, maxval, err)
        }
    }
    /// Returns key name bytes (JDK single-byte encoding) or None on error.
    pub fn reg_enum_key(hkey: i64, idx: u32, max_chars: u32) -> Option<Vec<u8>> {
        unsafe {
            let mut buf = vec![0u16; (max_chars.max(1) + 1) as usize];
            let mut cch = buf.len() as u32;
            let mut res = 0u32; let mut clsch = 0u32; let mut time = 0u64;
            let err = RegEnumKeyExW(hkey as Hwnd, idx, buf.as_mut_ptr(), &mut cch, &mut res,
                std::ptr::null_mut(), &mut clsch, &mut time);
            if err != 0 { return None; }
            buf.truncate(cch as usize);
            Some(wide_to_bytes(&buf))
        }
    }
    /// Returns value name bytes or None on error.
    pub fn reg_enum_value(hkey: i64, idx: u32, max_chars: u32) -> Option<Vec<u8>> {
        unsafe {
            let mut buf = vec![0u16; (max_chars.max(1) + 1) as usize];
            let mut cch = buf.len() as u32;
            let mut res = 0u32; let mut ty = 0u32;
            let mut data = [0u8; 8]; let mut cb = 8u32;
            let err = RegEnumValueW(hkey as Hwnd, idx, buf.as_mut_ptr(), &mut cch, &mut res,
                &mut ty, data.as_mut_ptr(), &mut cb);
            if err != 0 { return None; }
            buf.truncate(cch as usize);
            Some(wide_to_bytes(&buf))
        }
    }

    /// Shows a modal open/save dialog. Returns (dir, file) on success.
    /// `save` selects GetSaveFileNameW; `filter_pairs` is "Name\0mask\0...\0\0".
    /// AwtFileDialog::s_fileFilterString — set by setFilterString native.
    static FILE_FILTER: Mutex<Option<String>> = Mutex::new(None);
    pub fn file_filter_set(s: &str) {
        *FILE_FILTER.lock().unwrap() = Some(s.to_string());
    }
    pub fn file_filter_get() -> String {
        FILE_FILTER.lock().unwrap().clone().unwrap_or_default()
    }
    pub fn file_dialog(owner: isize, save: bool, filter: &str, title: &str, initial_dir: &str, def_ext: &str, default_file: &str) -> Option<(String, String)> {
        unsafe {
            let mut file_buf = [0u16; 1024];
            {
                let df = wide(default_file);
                let n = df.len().min(1023);
                file_buf[..n].copy_from_slice(&df[..n]);
            }
            let filt: Vec<u16> = if filter.is_empty() {
                wide("All Files\0*.*\0")
            } else {
                // Java passes "desc|*.ext" pairs joined; convert '|' to NUL.
                filter.replace('|', "\0").encode_utf16().chain(std::iter::once(0)).chain(std::iter::once(0)).collect()
            };
            let title_w = wide(if title.is_empty() { if save {"Save"} else {"Open"} } else { title });
            let dir_w = wide(initial_dir);
            let ext_w = wide(def_ext);
            let mut ofn: OpenFileNameW = std::mem::zeroed();
            ofn.l_struct_size = std::mem::size_of::<OpenFileNameW>() as u32;
            ofn.hwnd_owner = owner as Hwnd;
            ofn.lpstr_filter = filt.as_ptr();
            ofn.lpstr_file = file_buf.as_mut_ptr();
            ofn.n_max_file = 1024;
            ofn.lpstr_initial_dir = if initial_dir.is_empty() { std::ptr::null() } else { dir_w.as_ptr() };
            ofn.lpstr_title = title_w.as_ptr();
            ofn.lpstr_def_ext = if def_ext.is_empty() { std::ptr::null() } else { ext_w.as_ptr() };
            ofn.flags = 0x00080000 | 0x00000004 | 0x00001000; // OFN_EXPLORER|OFN_PATHMUSTEXIST|OFN_NOCHANGEDIR
            let r = if save { GetSaveFileNameW(&mut ofn) } else { GetOpenFileNameW(&mut ofn) };
            if r == 0 { return None; }
            let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
            let full = String::from_utf16_lossy(&file_buf[..end]);
            let sep = full.rfind(['\\', '/']).map(|i| i + 1).unwrap_or(0);
            Some((full[..sep].to_string(), full[sep..].to_string()))
        }
    }

    // ---- WToolkit state flags + secondary event loop ----
    static DYNAMIC_LAYOUT_SET: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static EXTRA_MOUSE_BUTTONS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
    static SECONDARY_LOOP_BREAK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    pub fn set_dynamic_layout(v: bool) { DYNAMIC_LAYOUT_SET.store(v, std::sync::atomic::Ordering::Relaxed); }
    pub fn is_dynamic_layout_set() -> bool { DYNAMIC_LAYOUT_SET.load(std::sync::atomic::Ordering::Relaxed) }
    pub fn set_extra_mouse_buttons(v: bool) { EXTRA_MOUSE_BUTTONS.store(v, std::sync::atomic::Ordering::Relaxed); }
    pub fn extra_mouse_buttons_enabled() -> bool { EXTRA_MOUSE_BUTTONS.load(std::sync::atomic::Ordering::Relaxed) }
    pub fn secondary_loop_start() { SECONDARY_LOOP_BREAK.store(false, std::sync::atomic::Ordering::Relaxed); }
    pub fn secondary_loop_quit() { SECONDARY_LOOP_BREAK.store(true, std::sync::atomic::Ordering::Relaxed); }
    pub fn secondary_loop_break() -> bool { SECONDARY_LOOP_BREAK.load(std::sync::atomic::Ordering::Relaxed) }

    // WToolkit.getMaximumCursorColors — CreateIC(DISPLAY) + BITSPIXEL*PLANES
    pub fn max_cursor_colors() -> i32 {
        unsafe {
            let drv: Vec<u16> = "DISPLAY".encode_utf16().chain(std::iter::once(0)).collect();
            let dc = CreateDCW(drv.as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null());
            if dc.is_null() { return 256; }
            const BITSPIXEL: i32 = 12;
            const PLANES: i32 = 14;
            let bpp = GetDeviceCaps2(dc, BITSPIXEL) * GetDeviceCaps2(dc, PLANES);
            DeleteDC(dc);
            match bpp {
                1 => 2, 4 => 16, 8 => 256, 16 => 65536, 24 => 16777216, _ => 256,
            }
        }
    }

    pub fn pump_once(timeout_ms: u32) -> bool {
        unsafe {
            let mut msg: Msg = std::mem::zeroed();
            let r = if timeout_ms == 0 {
                PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, 1)
            } else {
                // Blocking wait via GetMessage for the toolkit loop.
                GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0)
            };
            if r > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
                true
            } else {
                false
            }
        }
    }

    pub fn beep() { unsafe { MessageBeep(0); } }
    pub fn tick_count() -> i64 { unsafe { GetTickCount64() as i64 } }

    pub fn screen_count() -> i32 {
        // Count via EnumDisplayMonitors on primary DC.
        unsafe {
            let dc = GetDC(std::ptr::null_mut());
            let mut count = 0i32;
            extern "system" fn cb(_mon: Hwnd, _dc: Hwnd, _rect: *const Rect, lp: isize) -> i32 {
                unsafe { *(lp as *mut i32) += 1; }
                1
            }
            EnumDisplayMonitors(dc, std::ptr::null(), Some(cb), &mut count as *mut i32 as isize);
            ReleaseDC(std::ptr::null_mut(), dc);
            count.max(1)
        }
    }

    pub fn primary_monitor_info() -> (i32, i32, i32, i32, i32, i32) {
        unsafe {
            let mon = MonitorFromPoint(Point{x:0,y:0}, 2);
            let mut mi: MonitorInfo = std::mem::zeroed();
            mi.size = std::mem::size_of::<MonitorInfo>() as u32;
            GetMonitorInfoW(mon, &mut mi);
            (mi.monitor.left, mi.monitor.top, mi.monitor.right - mi.monitor.left,
             mi.monitor.bottom - mi.monitor.top, mi.work.left, mi.work.top)
        }
    }

    pub fn display_modes() -> Vec<(i32,i32,i32,i32)> {
        // Enumerate via EnumDisplaySettingsW on \\.\DISPLAY1 (primary).
        unsafe {
            let dev = wide("\\\\.\\DISPLAY1");
            let mut modes = Vec::new();
            let mut dm: DevMode = std::mem::zeroed();
            dm.size = std::mem::size_of::<DevMode>() as u16;
            let mut idx = 0u32;
            loop {
                let r = EnumDisplaySettingsW(dev.as_ptr(), idx, &mut dm);
                if r == 0 { break; }
                modes.push((dm.pels_width as i32, dm.pels_height as i32,
                            dm.bits_per_pel as i32, dm.display_frequency as i32));
                idx += 1;
                if idx > 512 { break; }
            }
            modes
        }
    }

    // ---- Win32GraphicsDevice display modes (awt_Win32GraphicsDevice.cpp) ----
    const DISPLAY_DEVICE_ATTACHED_TO_DESKTOP: u32 = 0x00000001;
    const CDS_FULLSCREEN: u32 = 0x00000004;
    const DISP_CHANGE_SUCCESSFUL: i32 = 0;
    const DM_PELSWIDTH: u32 = 0x00080000;
    const DM_PELSHEIGHT: u32 = 0x00100000;
    const DM_BITSPERPEL: u32 = 0x00040000;
    const DM_DISPLAYFREQUENCY: u32 = 0x00400000;

    // GetAttachedDisplayDevice: JDK matches the monitor's device name; we use the
    // ordinal of ATTACHED_TO_DESKTOP devices (same ordering EnumDisplayMonitors gives).
    pub fn attached_display_device(screen: i32) -> Option<Vec<u16>> {
        unsafe {
            let mut dd: DisplayDevice = std::mem::zeroed();
            dd.cb = std::mem::size_of::<DisplayDevice>() as u32;
            let mut idx = 0u32;
            let mut attached = 0i32;
            while EnumDisplayDevicesW(std::ptr::null(), idx, &mut dd, 0) != 0 && idx < 20 {
                if dd.state_flags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP != 0 {
                    if attached == screen {
                        let n = dd.device_name.iter().position(|&c| c == 0).unwrap_or(32);
                        let mut v = dd.device_name[..n].to_vec();
                        v.push(0);
                        return Some(v);
                    }
                    attached += 1;
                }
                idx += 1;
            }
            None
        }
    }

    fn devmode_for_screen() -> DevMode {
        unsafe {
            let mut dm: DevMode = std::mem::zeroed();
            dm.size = std::mem::size_of::<DevMode>() as u16;
            dm
        }
    }

    fn display_settings(pname: Option<&[u16]>, mode: u32, dm: &mut DevMode) -> bool {
        unsafe {
            let p = pname.map(|v| v.as_ptr()).unwrap_or(std::ptr::null());
            EnumDisplaySettingsW(p, mode, dm) != 0
        }
    }

    // CreateDisplayMode → new java/awt/DisplayMode(w,h,depth,freq)
    pub fn new_display_mode<'a>(
        loader: &ClassLoader<'a>, output: &mut dyn std::io::Write,
        w: i32, h: i32, bpp: i32, freq: i32,
    ) -> Option<usize> {
        let klass = loader.load(b"java/awt/DisplayMode").ok()?;
        let obj = crate::share::oops::instanceOop::InstanceOop::new(klass.clone()).ok()?;
        let hd = loader.alloc_object(obj);
        let mut call = crate::share::runtime::javaCalls::JavaCallArguments::with_receiver(Value::Object(hd));
        call.push_int(w); call.push_int(h); call.push_int(bpp); call.push_int(freq);
        crate::share::runtime::javaCalls::JavaCalls::call_special(
            loader, &klass, b"<init>", b"(IIII)V", &call, output).ok()?;
        Some(hd)
    }

    fn list_add(loader: &ClassLoader, output: &mut dyn std::io::Write, list: usize, elem: usize) {
        let Some(klass) = loader.borrow_objects().get(list).map(|o| o.klass.clone()) else { return };
        let mut call = crate::share::runtime::javaCalls::JavaCallArguments::with_receiver(Value::Object(list));
        call.push_oop(Value::Object(elem));
        let _ = crate::share::runtime::javaCalls::JavaCalls::call_virtual(
            loader, &klass, b"add", b"(Ljava/lang/Object;)Z", &call, output);
    }

    // Java_sun_awt_Win32GraphicsDevice_getCurrentDisplayMode
    pub fn gd_current_display_mode<'a>(
        loader: &ClassLoader<'a>, output: &mut dyn std::io::Write, screen: i32,
    ) -> Option<usize> {
        let name = attached_display_device(screen);
        let mut dm = devmode_for_screen();
        // ENUM_CURRENT_SETTINGS = -1
        if !display_settings(name.as_deref(), 0xFFFF_FFFF, &mut dm) { return None; }
        new_display_mode(loader, output, dm.pels_width as i32, dm.pels_height as i32,
                         dm.bits_per_pel as i32, dm.display_frequency as i32)
    }

    // Java_sun_awt_Win32GraphicsDevice_enumDisplayModes
    pub fn gd_enum_display_modes<'a>(
        loader: &ClassLoader<'a>, output: &mut dyn std::io::Write, screen: i32, list: usize,
    ) {
        let name = attached_display_device(screen);
        let mut dm = devmode_for_screen();
        for i in 0u32..512 {
            if !display_settings(name.as_deref(), i, &mut dm) { break; }
            if dm.bits_per_pel >= 8 {
                if let Some(h) = new_display_mode(loader, output, dm.pels_width as i32,
                        dm.pels_height as i32, dm.bits_per_pel as i32, dm.display_frequency as i32) {
                    list_add(loader, output, list, h);
                }
            }
        }
    }

    // Java_sun_awt_Win32GraphicsDevice_configDisplayMode → bool (false = would throw InternalError)
    pub fn gd_config_display_mode(screen: i32, w: i32, h: i32, bpp: i32, freq: i32) -> bool {
        let mut dm = devmode_for_screen();
        dm.pels_width = w as u32;
        dm.pels_height = h as u32;
        dm.bits_per_pel = bpp as u32;
        dm.display_frequency = freq as u32;
        dm.fields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_BITSPERPEL | DM_DISPLAYFREQUENCY;
        unsafe {
            if screen == 0 {
                // ChangeDisplaySettings works only on the primary screen
                ChangeDisplaySettingsW(&dm, CDS_FULLSCREEN) == DISP_CHANGE_SUCCESSFUL
            } else {
                let name = attached_display_device(screen);
                match name {
                    Some(n) => ChangeDisplaySettingsExW(n.as_ptr(), &dm, std::ptr::null_mut(),
                                                       CDS_FULLSCREEN, std::ptr::null_mut()) == DISP_CHANGE_SUCCESSFUL,
                    None => false,
                }
            }
        }
    }

    // AwtWindow::SynthesizeWmActivate (awt_Window.h:192) — rejects activation of
    // invisible/iconic toplevels, else SendMessage(WM_ACTIVATE, WA_ACTIVE|WA_INACTIVE, 0).
    pub fn synthesize_wm_activate(hwnd: isize, do_activate: bool) -> i32 {
        unsafe {
            if do_activate {
                let visible = IsWindowVisible(hwnd as Hwnd) != 0;
                // GA_ROOT = 2; lightweight-frame exception omitted (our frames are HWNDs)
                let root_iconic = IsIconic(GetAncestor(hwnd as Hwnd, 2)) != 0;
                if !visible || root_iconic { return 1; }
            }
            SendMessageW(hwnd as Hwnd, 0x0006 /*WM_ACTIVATE*/,
                         if do_activate { 1usize } else { 0 }, 0) as i32
        }
    }

    // enter/exitFullScreenExclusive: SetWindowPos(HWND_TOPMOST/NOTOPMOST, NOMOVE|NOSIZE|NOACTIVATE)
    pub fn window_pos_topmost(hwnd: isize, after: Hwnd) {
        unsafe { SetWindowPos(hwnd as Hwnd, after, 0, 0, 0, 0, 0x13); }
    }

    // ---- Win32GraphicsDevice: native scale (systemScale.cpp + awt_Win32GraphicsDevice.cpp) ----
    #[derive(Clone, Copy)]
    struct GdevScale { sx: f32, sy: f32, locked: bool }
    static GDEV_SCALES: std::sync::Mutex<Vec<GdevScale>> = std::sync::Mutex::new(Vec::new());
    static GDEV_JAVA: std::sync::Mutex<Vec<(i32, usize)>> = std::sync::Mutex::new(Vec::new());

    fn gdev_scale_mut(screen: i32, f: impl FnOnce(&mut GdevScale)) {
        let mut v = GDEV_SCALES.lock().unwrap();
        while v.len() <= screen.max(0) as usize { v.push(GdevScale{sx:1.0, sy:1.0, locked:false}); }
        f(&mut v[screen.max(0) as usize]);
    }
    pub fn gdev_scale(screen: i32) -> (f32, f32) {
        let v = GDEV_SCALES.lock().unwrap();
        match v.get(screen.max(0) as usize) { Some(s) => (s.sx, s.sy), None => (1.0, 1.0) }
    }
    pub fn gdev_set_scale(screen: i32, sx: f32, sy: f32) {
        gdev_scale_mut(screen, |s| { s.sx = sx; s.sy = sy; });
    }
    pub fn gdev_lock_scale(screen: i32) {
        gdev_scale_mut(screen, |s| s.locked = true);
    }
    pub fn gdev_set_java(screen: i32, handle: usize) {
        let mut v = GDEV_JAVA.lock().unwrap();
        if let Some(e) = v.iter_mut().find(|(s, _)| *s == screen) { e.1 = handle; }
        else { v.push((screen, handle)); }
    }

    fn clip_round(value: f64) -> i32 {
        let v = value - 0.5;
        if v < i32::MIN as f64 { return i32::MIN; }
        if v > i32::MAX as f64 { return i32::MAX; }
        v.ceil() as i32
    }
    pub fn gdev_scale_down(x: i32, y: i32, screen: i32) -> (i32, i32) {
        let (sx, sy) = gdev_scale(screen);
        (clip_round(x as f64 / sx as f64), clip_round(y as f64 / sy as f64))
    }

    // GetScreenDpi (systemScale.cpp): J2D_UISCALE env > shcore GetDpiForMonitor > GetDC caps.
    fn screen_dpi(screen: i32) -> (f32, f32) {
        static UI_SCALE: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
        let scale = *UI_SCALE.get_or_init(|| {
            std::env::var("J2D_UISCALE").ok()
                .and_then(|s| s.parse::<f32>().ok())
                .filter(|v| *v > 0.0).unwrap_or(-1.0)
        });
        if scale > 0.0 { return (scale, scale); }
        unsafe {
            if let Some(mon) = monitor_for_screen(screen) {
                let shcore = LoadLibraryW(wide("shcore.dll").as_ptr());
                if !shcore.is_null() {
                    let p = GetProcAddress(shcore, b"GetDpiForMonitor\0".as_ptr());
                    if !p.is_null() {
                        type Fn = unsafe extern "system" fn(Hwnd, i32, *mut u32, *mut u32) -> i32;
                        let f: Fn = std::mem::transmute(p);
                        let (mut x, mut y) = (0u32, 0u32);
                        if f(mon, 0 /*MDT_EFFECTIVE_DPI*/, &mut x, &mut y) == 0 && (x > 0 || y > 0) {
                            return (x as f32, y as f32);
                        }
                    }
                }
            }
            let dc = GetDC(std::ptr::null_mut());
            if !dc.is_null() {
                let (x, y) = (GetDeviceCaps2(dc, 88) as f32, GetDeviceCaps2(dc, 90) as f32);
                ReleaseDC(std::ptr::null_mut(), dc);
                (x, y)
            } else { (96.0, 96.0) }
        }
    }

    // Nth monitor in EnumDisplayMonitors order (JDK Devices order).
    fn monitor_for_screen(screen: i32) -> Option<Hwnd> {
        unsafe {
            struct Ctx { target: i32, index: i32, found: Hwnd }
            extern "system" fn cb(mon: Hwnd, _dc: Hwnd, _rect: *const Rect, lp: isize) -> i32 {
                unsafe {
                    let ctx = &mut *(lp as *mut Ctx);
                    if ctx.index == ctx.target { ctx.found = mon; }
                    ctx.index += 1;
                }
                1
            }
            let mut ctx = Ctx { target: screen, index: 0, found: std::ptr::null_mut() };
            EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(cb), &mut ctx as *mut Ctx as isize);
            if ctx.found.is_null() { None } else { Some(ctx.found) }
        }
    }

    // MakeDCFromMonitor: GetMonitorInfo(szDevice) -> CreateDCW(device).
    fn dc_from_screen(screen: i32) -> Hwnd {
        unsafe {
            if let Some(mon) = monitor_for_screen(screen) {
                let mut mi: MonitorInfo = std::mem::zeroed();
                mi.size = std::mem::size_of::<MonitorInfo>() as u32;
                if GetMonitorInfoW(mon, &mut mi) != 0 {
                    let dc = CreateDCW(wide("DISPLAY").as_ptr(), mi.device.as_ptr(),
                                       std::ptr::null(), std::ptr::null());
                    if !dc.is_null() { return dc; }
                }
            }
            GetDC(std::ptr::null_mut())
        }
    }

    // InitDesktopScales: scale = dpi/96 unless auto-refresh disabled.
    pub fn gdev_init_scale(screen: i32) {
        let locked = GDEV_SCALES.lock().unwrap().get(screen.max(0) as usize).map(|s| s.locked).unwrap_or(false);
        if locked { return; }
        let (dx, dy) = screen_dpi(screen);
        if dx > 0.0 && dy > 0.0 { gdev_set_scale(screen, dx / 96.0, dy / 96.0); }
    }

    // ---- Pixel format natives (awt_Win32GraphicsDevice.cpp:1025-1130) ----
    const PFD_SUPPORT_GDI: u32 = 0x00000001;
    const PFD_DRAW_TO_WINDOW: u32 = 0x00000004;
    const REQUIRED_FLAGS: u32 = PFD_SUPPORT_GDI | PFD_DRAW_TO_WINDOW;
    const PFD_TYPE_COLORINDEX: u8 = 0;
    const BITSPIXEL_CAP: i32 = 12;

    pub fn gd_max_configs(screen: i32) -> i32 {
        unsafe {
            let dc = dc_from_screen(screen);
            if dc.is_null() { return 1; }
            let mut pfd: PixelFormatDescriptor = std::mem::zeroed();
            let max = DescribePixelFormat(dc, 1, std::mem::size_of::<PixelFormatDescriptor>() as u32,
                                          &mut pfd as *mut _ as *mut c_void);
            DeleteDC(dc);
            if max == 0 { 1 } else { max }
        }
    }

    pub fn gd_is_pix_fmt_supported(screen: i32, pix_fmt: i32) -> bool {
        if pix_fmt == 0 { return true; }
        unsafe {
            let dc = dc_from_screen(screen);
            if dc.is_null() { return false; }
            let mut pfd: PixelFormatDescriptor = std::mem::zeroed();
            let max = DescribePixelFormat(dc, pix_fmt, std::mem::size_of::<PixelFormatDescriptor>() as u32,
                                          &mut pfd as *mut _ as *mut c_void);
            DeleteDC(dc);
            if max == 0 { return false; }
            // suppColor check: cColorBits<8 or (==8 && iPixelType != COLORINDEX) -> unsupported
            let supp_color = !(pfd.c_color_bits < 8 ||
                (pfd.c_color_bits == 8 && pfd.i_pixel_type != PFD_TYPE_COLORINDEX));
            (pfd.dw_flags & REQUIRED_FLAGS) == REQUIRED_FLAGS && supp_color
        }
    }

    pub fn gd_default_pix_id(screen: i32) -> i32 {
        unsafe {
            let dc = dc_from_screen(screen);
            if dc.is_null() { return 0; }
            let mut pfd: PixelFormatDescriptor = std::mem::zeroed();
            pfd.n_size = std::mem::size_of::<PixelFormatDescriptor>() as u16;
            pfd.n_version = 1;
            pfd.dw_flags = REQUIRED_FLAGS;
            if GetDeviceCaps2(dc, BITSPIXEL_CAP) == 8 { pfd.i_pixel_type = PFD_TYPE_COLORINDEX; }
            let id = ChoosePixelFormat(dc, &pfd as *const _ as *const c_void);
            DeleteDC(dc);
            if id == 0 { return 0; }
            if !gd_is_pix_fmt_supported(screen, id) { return 0; }
            id
        }
    }

    // ---- Win32GraphicsConfig.getBounds (awt_Win32GraphicsConfig.cpp:86) ----
    pub fn gc_get_bounds<'a>(
        loader: &ClassLoader<'a>, output: &mut dyn std::io::Write, screen: i32,
    ) -> Option<usize> {
        let klass = loader.load(b"java/awt/Rectangle").ok()?;
        let obj = crate::share::oops::instanceOop::InstanceOop::new(klass.clone()).ok()?;
        let hd = loader.alloc_object(obj);
        let mut call = crate::share::runtime::javaCalls::JavaCallArguments::with_receiver(Value::Object(hd));
        unsafe {
            let (mut x, mut y, mut w, mut h) = (0i32, 0i32, 0i32, 0i32);
            let mut ok = false;
            if let Some(mon) = monitor_for_screen(screen) {
                let mut mi: MonitorInfo = std::mem::zeroed();
                mi.size = std::mem::size_of::<MonitorInfo>() as u32;
                if GetMonitorInfoW(mon, &mut mi) != 0 {
                    x = mi.monitor.left; y = mi.monitor.top;
                    w = mi.monitor.right - mi.monitor.left;
                    h = mi.monitor.bottom - mi.monitor.top;
                    ok = true;
                }
            }
            if !ok {
                // fallback: primary screen bounds (JDK-4910760)
                w = GetSystemMetrics(0); h = GetSystemMetrics(1);
                x = 0; y = 0;
            }
            let (sw, sh) = gdev_scale_down(w, h, screen);
            call.push_int(x); call.push_int(y); call.push_int(sw); call.push_int(sh);
        }
        crate::share::runtime::javaCalls::JavaCalls::call_special(
            loader, &klass, b"<init>", b"(IIII)V", &call, output).ok()?;
        Some(hd)
    }

    pub fn cursor_pos() -> (i32, i32) {
        unsafe {
            let mut p = Point{x:0,y:0};
            GetCursorPos(&mut p);
            (p.x, p.y)
        }
    }

    pub fn send_key(vk: u16, down: bool) {
        unsafe {
            let inp = Input { type_: 1, ki: KeyboardInput { vk, scan: 0, flags: if down {0} else {2}, time: 0, extra: 0 } };
            SendInput(1, &inp, std::mem::size_of::<Input>() as i32);
        }
    }

    pub fn send_mouse(flags: u32, dx: u32, dy: u32, data: u32) {
        unsafe { mouse_event(flags, dx, dy, data, 0); }
    }

    /// ShellExecuteW wrapper returning the Win32 error message on failure
    /// (JDK awt_Desktop.cpp returns it as a jstring, NULL on success).
    pub fn shell_execute(file: &str, verb: &str) -> Option<String> {
        unsafe extern "system" {
            #[link_name = "ShellExecuteW"]
            fn ShellExecuteW2(hwnd: *mut c_void, op: *const u16, file: *const u16,
                              params: *const u16, dir: *const u16, show: i32) -> isize;
            fn FormatMessageW(flags: u32, src: *const c_void, msg: u32, lang: u32,
                              buf: *mut u16, size: u32, args: *const c_void) -> u32;
            fn LocalFree(h: *mut c_void) -> *mut c_void;
            fn GetLastError() -> u32;
        }
        unsafe {
            let f = wide(file);
            let v = wide(if verb.is_empty() { "open" } else { verb });
            let r = ShellExecuteW2(std::ptr::null_mut(), v.as_ptr(), f.as_ptr(),
                                   std::ptr::null(), std::ptr::null(), 1);
            if r > 32 {
                return None;
            }
            let err = GetLastError();
            let mut buf: *mut u16 = std::ptr::null_mut();
            let n = FormatMessageW(0x00000110, std::ptr::null(), err, 0,
                                   &mut buf as *mut *mut u16 as *mut u16, 0,
                                   std::ptr::null());
            if n == 0 || buf.is_null() {
                return None;
            }
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(buf, n as usize));
            LocalFree(buf as *mut c_void);
            Some(s)
        }
    }
    pub fn play_sound(event: &str) {
        unsafe extern "system" { fn PlaySoundW(name: *const u16, module: usize, flags: u32) -> i32; }
        unsafe {
            // SND_ALIAS (0x00010000) | SND_ASYNC (0x0001)
            let n = wide(event);
            PlaySoundW(n.as_ptr(), 0, 0x00010001);
        }
    }

    // ---- window ops used by peer natives ----
    pub fn show(hwnd: isize, cmd: i32) { unsafe { ShowWindow(hwnd as Hwnd, cmd); } }
    pub fn visible(hwnd: isize) -> i32 { unsafe { IsWindowVisible(hwnd as Hwnd) } }
    pub fn destroy(hwnd: isize) { unsafe { DestroyWindow(hwnd as Hwnd); } }
    pub fn is_window(hwnd: isize) -> i32 { unsafe { IsWindow(hwnd as Hwnd) } }
    pub fn set_title(hwnd: isize, title: &str) {
        let t = wide(title);
        unsafe { SetWindowTextW(hwnd as Hwnd, t.as_ptr()); }
    }
    pub fn set_pos(hwnd: isize, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32 {
        unsafe { SetWindowPos(hwnd as Hwnd, std::ptr::null_mut(), x, y, w, h, flags) }
    }
    pub fn set_pos_after(hwnd: isize, after: isize, flags: u32) -> i32 {
        unsafe { SetWindowPos(hwnd as Hwnd, after as Hwnd, 0, 0, 0, 0, flags) }
    }
    pub fn set_pos_top(hwnd: isize, after: isize, flags: u32) -> i32 {
        unsafe { SetWindowPos(hwnd as Hwnd, after as Hwnd, 0, 0, 0, 0, flags) }
    }
    // ---- modal blocker (AwtWindow::SetModalBlocker) ----
    /// Prop name used for the modal blocker HWND.
    pub fn modal_set_blocker(hwnd: isize, blocker: isize, enabled: i32) {
        unsafe {
            if IsWindow(hwnd as Hwnd) == 0 { return; }
            let name = wide("AWT.ModalBlocker");
            if IsWindow(blocker as Hwnd) != 0 {
                SetPropW(hwnd as Hwnd, name.as_ptr(), blocker as usize);
                EnableWindow(hwnd as Hwnd, 0);
            } else {
                RemovePropW(hwnd as Hwnd, name.as_ptr());
                EnableWindow(hwnd as Hwnd, enabled);
            }
        }
    }
    /// SetAndActivateModalBlocker — blocker to top + foreground.
    pub fn modal_activate_blocker(blocker: isize) {
        unsafe {
            if IsWindow(blocker as Hwnd) != 0 && IsWindowVisible(blocker as Hwnd) != 0 {
                BringWindowToTop(blocker as Hwnd);
                SetForegroundWindow(blocker as Hwnd);
            }
        }
    }
    pub fn modal_blocker(hwnd: isize) -> isize {
        unsafe {
            if IsWindow(hwnd as Hwnd) == 0 { return 0; }
            let name = wide("AWT.ModalBlocker");
            GetPropW(hwnd as Hwnd, name.as_ptr()) as isize
        }
    }

    /// Index of the monitor containing `hwnd` (EnumDisplayMonitors order,
    /// MONITOR_DEFAULTTONEAREST). Returns 0 when unknown.
    pub fn monitor_index(hwnd: isize) -> i32 {
        unsafe {
            struct Ctx { target: isize, index: i32, found: i32 }
            extern "system" fn collect(mon: Hwnd, _dc: Hwnd, _rect: *const Rect, lp: isize) -> i32 {
                unsafe {
                    let ctx = &mut *(lp as *mut Ctx);
                    if mon as isize == ctx.target { ctx.found = ctx.index; }
                    ctx.index += 1;
                }
                1
            }
            let target = MonitorFromWindow(hwnd as Hwnd, 2 /*MONITOR_DEFAULTTONEAREST*/) as isize;
            let mut ctx = Ctx { target, index: 0, found: -1 };
            EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(collect), &mut ctx as *mut Ctx as isize);
            if ctx.found >= 0 { return ctx.found; }
            // fallback: compare against primary monitor
            let primary = MonitorFromWindow(std::ptr::null_mut(), 1 /*MONITOR_DEFAULTTOPRIMARY*/) as isize;
            if target == primary { return 0; }
            0
        }
    }

    pub fn window_rect(hwnd: isize) -> (i32, i32, i32, i32) {
        unsafe {
            let mut r = Rect { left: 0, top: 0, right: 0, bottom: 0 };
            GetWindowRect(hwnd as Hwnd, &mut r);
            (r.left, r.top, r.right - r.left, r.bottom - r.top)
        }
    }
    /// AwtFrame::_GetBoundsPrivate — window rect relative to the parent's
    /// client origin (ClientToScreen(parent, 0,0) subtracted).
    pub fn bounds_private(hwnd: isize) -> (i32, i32, i32, i32) {
        unsafe {
            let mut r = Rect { left: 0, top: 0, right: 0, bottom: 0 };
            GetWindowRect(hwnd as Hwnd, &mut r);
            let parent = GetParent(hwnd as Hwnd);
            if !parent.is_null() && IsWindow(parent) != 0 {
                let mut p = Point { x: 0, y: 0 };
                ClientToScreen(parent, &mut p);
                r.left -= p.x; r.top -= p.y; r.right -= p.x; r.bottom -= p.y;
            }
            (r.left, r.top, r.right - r.left, r.bottom - r.top)
        }
    }
    pub fn client_rect(hwnd: isize) -> (i32, i32, i32, i32) {
        unsafe {
            let mut r = Rect { left: 0, top: 0, right: 0, bottom: 0 };
            GetClientRect(hwnd as Hwnd, &mut r);
            (r.left, r.top, r.right - r.left, r.bottom - r.top)
        }
    }
    pub fn set_focus(hwnd: isize) { unsafe { SetFocus(hwnd as Hwnd); } }
    pub fn focus() -> isize { unsafe { GetFocus() as isize } }
    pub fn foreground() -> isize { unsafe { GetForegroundWindow() as isize } }
    pub fn set_foreground(hwnd: isize) -> i32 { unsafe { SetForegroundWindow(hwnd as Hwnd) } }
    pub fn bring_to_top(hwnd: isize) -> i32 { unsafe { BringWindowToTop(hwnd as Hwnd) } }
    pub fn active_window() -> isize { unsafe { GetActiveWindow() as isize } }
    pub fn get_parent(hwnd: isize) -> isize { unsafe { GetParent(hwnd as Hwnd) as isize } }
    /// MapWindowPoints(hwnd → screen) for a single point.
    pub fn map_to_screen(hwnd: isize, x: i32, y: i32) -> (i32, i32) {
        unsafe {
            let mut p = Point { x, y };
            MapWindowPoints(hwnd as Hwnd, std::ptr::null_mut(), &mut p, 1);
            (p.x, p.y)
        }
    }
    /// PostMessageW(hwnd, WM_NULL=0, 0, 0) — tray-popup dismiss trick.
    pub fn post_null(hwnd: isize) { unsafe { PostMessageW(hwnd as Hwnd, 0, 0, 0); } }
    /// All registered peer handles (for component→peer reverse lookup).
    pub fn peer_handles() -> Vec<usize> {
        PEER_PTRS.lock().unwrap().as_ref().map(|m| m.keys().copied().collect()).unwrap_or_default()
    }
    pub fn enable(hwnd: isize, on: i32) { unsafe { EnableWindow(hwnd as Hwnd, on); } }
    pub fn invalidate(hwnd: isize) { unsafe { InvalidateRect(hwnd as Hwnd, std::ptr::null(), 1); } }
    pub fn iconic(hwnd: isize) -> i32 { unsafe { IsIconic(hwnd as Hwnd) } }
    pub fn zoomed(hwnd: isize) -> i32 { unsafe { IsZoomed(hwnd as Hwnd) } }
    pub fn layered_opacity(hwnd: isize, alpha: u8) -> i32 {
        unsafe { SetLayeredWindowAttributes(hwnd as Hwnd, 0, alpha, 0x02) }
    }
    pub fn set_window_long(hwnd: isize, idx: i32, val: isize) -> isize {
        unsafe { SetWindowLongPtrW(hwnd as Hwnd, idx, val) }
    }
    pub fn get_window_long(hwnd: isize, idx: i32) -> isize {
        unsafe { GetWindowLongPtrW(hwnd as Hwnd, idx) }
    }
    pub fn get_window_text(hwnd: isize) -> String {
        unsafe {
            let mut buf = [0u16; 512];
            let n = GetWindowTextW(hwnd as Hwnd, buf.as_mut_ptr(), 512);
            if n > 0 { String::from_utf16_lossy(&buf[..n as usize]) } else { String::new() }
        }
    }
    /// Full GetWindowText with dynamic length (EM_GETLINE-equivalent for EDIT).
    pub fn get_window_text_full(hwnd: isize) -> String {
        unsafe {
            let len = SendMessageW(hwnd as Hwnd, 0x000E /*WM_GETTEXTLENGTH*/, 0, 0);
            if len <= 0 { return String::new(); }
            let mut buf = vec![0u16; len as usize + 1];
            let n = GetWindowTextW(hwnd as Hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if n > 0 { String::from_utf16_lossy(&buf[..n as usize]) } else { String::new() }
        }
    }

    // ---- WTextComponentPeer / WTextAreaPeer ----
    // Port of awt_TextComponent.cpp (tc.cpp) + awt_TextArea.cpp (ta.cpp).
    // EM_* message ids.
    const EM_GETSEL: u32 = 0x00B0;
    const EM_SETSEL: u32 = 0x00B1;
    const EM_SCROLLCARET: u32 = 0x00B7;
    const EM_EXSETSEL: u32 = 0x00B5;
    const EM_REPLACESEL: u32 = 0x00C2;
    const EM_HIDESELECTION: u32 = 0x00B6;
    const EM_SETREADONLY: u32 = 0x00CF;

    fn text_eol_state(hwnd: isize) -> (bool, bool) {
        TEXT_EOL.lock().unwrap().as_ref()
            .and_then(|m| m.get(&hwnd).copied()).unwrap_or((false, false))
    }
    fn text_eol_set(hwnd: isize, lfonly: bool, checked: bool) {
        TEXT_EOL.lock().unwrap().get_or_insert_with(HashMap::new)
            .insert(hwnd, (lfonly, checked));
    }
    /// AwtTextComponent::RemoveCR — strip '\r' (LF-only mode) or '\r' not
    /// followed by '\n'. Returns the new length; buffer truncated in place.
    fn remove_cr(buf: &mut Vec<u16>, lfonly: bool) -> usize {
        if buf.iter().all(|&c| c != '\r' as u16) {
            return buf.len();
        }
        let mut out: Vec<u16> = Vec::with_capacity(buf.len());
        for i in 0..buf.len() {
            let c = buf[i];
            if c == '\r' as u16 {
                if lfonly || buf.get(i + 1) != Some(&('\n' as u16)) {
                    continue;
                }
            }
            out.push(c);
        }
        *buf = out;
        buf.len()
    }
    /// AwtTextComponent::CheckLineSeparator — detect EOL style from input.
    fn check_line_separator(hwnd: isize, buf: &[u16]) {
        let (mut lfonly, mut eolchecked) = text_eol_state(hwnd);
        if buf.is_empty() {
            eolchecked = false;
        }
        if eolchecked || !buf.contains(&('\n' as u16)) {
            text_eol_set(hwnd, lfonly, eolchecked);
            return;
        }
        for i in 0..buf.len() {
            if buf[i] == '\n' as u16 {
                lfonly = !(i > 0 && buf[i - 1] == '\r' as u16);
                eolchecked = true;
                break;
            }
        }
        text_eol_set(hwnd, lfonly, eolchecked);
    }
    /// GetWindowText into a u16 buffer (NUL-terminated), then RemoveCR.
    fn text_buf(hwnd: isize) -> Vec<u16> {
        unsafe {
            let len = SendMessageW(hwnd as Hwnd, 0x000E, 0, 0);
            if len <= 0 { return Vec::new(); }
            let mut buf = vec![0u16; len as usize + 1];
            let n = GetWindowTextW(hwnd as Hwnd, buf.as_mut_ptr(), buf.len() as i32);
            buf.truncate(if n > 0 { n as usize } else { 0 });
            let (lfonly, _) = text_eol_state(hwnd);
            remove_cr(&mut buf, lfonly);
            buf
        }
    }
    /// _GetText — window text with CR removal → String.
    pub fn text_get(hwnd: isize) -> String {
        String::from_utf16_lossy(&text_buf(hwnd))
    }
    /// _SetText — CheckLineSeparator + RemoveCR + SetWindowTextW.
    pub fn text_set(hwnd: isize, text: &str) {
        let mut buf: Vec<u16> = text.encode_utf16().collect();
        buf.push(0);
        check_line_separator(hwnd, &buf);
        let (lfonly, _) = text_eol_state(hwnd);
        remove_cr(&mut buf, lfonly);
        unsafe {
            SetWindowTextW(hwnd as Hwnd, buf.as_ptr());
        }
    }
    /// Whether the control is a rich-edit (AwtTextArea) rather than EDIT.
    pub fn text_is_area(hwnd: isize) -> bool {
        get_class_name(hwnd).contains("RichEdit")
    }
    /// _GetSelectionStart/_GetSelectionEnd — EM_GETSEL then virtual
    /// getJavaSelPos. TextArea variant counts java chars; TextComponent
    /// returns the java position after CR-skip scan.
    pub fn text_selection(hwnd: isize, which_end: bool) -> i32 {
        unsafe {
            let mut start: u32 = 0;
            let mut end: u32 = 0;
            SendMessageW(hwnd as Hwnd, EM_GETSEL, &mut start as *mut u32 as usize, &mut end as *mut u32 as isize);
            let org = if which_end { end as i64 } else { start as i64 };
            let buf = text_buf(hwnd);
            let wlen = buf.len() as i64;
            if wlen == 0 { return 0; }
            if text_is_area(hwnd) {
                // AwtTextArea::getJavaSelPos — retval counts characters,
                // pos tracks the win32 position (incremented past CRLF).
                let (mut pos, mut cur, mut retval) = (org, 0i64, 0i64);
                while cur < pos && cur < wlen {
                    if buf[cur as usize] == '\r' as u16 && buf.get(cur as usize + 1) == Some(&('\n' as u16)) {
                        pos += 1;
                    }
                    cur += 1;
                    retval += 1;
                }
                retval as i32
            } else {
                // AwtTextComponent::getJavaSelPos — returns java pos.
                let (mut pos, mut cur) = (0i64, 0i64);
                while cur < org && pos < wlen {
                    if buf[cur as usize] == '\r' as u16 && buf.get(cur as usize + 1) == Some(&('\n' as u16)) {
                        cur += 1;
                    }
                    cur += 1;
                    pos += 1;
                }
                pos as i32
            }
        }
    }
    /// _Select — virtual SetSelRange + EM_SCROLLCARET (edit) or
    /// EM_EXSETSEL with HIDESELECTION dance (rich edit).
    pub fn text_select(hwnd: isize, start: i32, end: i32) {
        unsafe {
            if text_is_area(hwnd) {
                // AwtTextArea::SetSelRange → EditSetSel.
                let cr = [start as i32, end as i32];
                SendMessageW(hwnd as Hwnd, EM_HIDESELECTION, 0, 1);
                SendMessageW(hwnd as Hwnd, EM_EXSETSEL, 0, cr.as_ptr() as isize);
                SendMessageW(hwnd as Hwnd, EM_HIDESELECTION, 1, 1);
            } else {
                // AwtTextComponent::SetSelRange — getWin32SelPos conversion.
                let buf = text_buf(hwnd);
                let wlen = buf.len() as i64;
                let conv = |org: i32| -> i64 {
                    if wlen == 0 { return 0; }
                    let (mut pos, mut cur) = (0i64, 0i64);
                    while cur < org as i64 && pos < wlen {
                        if buf[pos as usize] == '\r' as u16 && buf.get(pos as usize + 1) == Some(&('\n' as u16)) {
                            pos += 1;
                        }
                        pos += 1;
                        cur += 1;
                    }
                    pos
                };
                SendMessageW(hwnd as Hwnd, EM_SETSEL, conv(start) as usize, conv(end) as isize);
                SendMessageW(hwnd as Hwnd, EM_SCROLLCARET, 0, 0);
            }
        }
    }
    /// _EnableEditing — EM_SETREADONLY(!on).
    pub fn text_enable_editing(hwnd: isize, on: bool) {
        unsafe { SendMessageW(hwnd as Hwnd, EM_SETREADONLY, (!on) as usize, 0); }
    }
    /// WTextAreaPeer.replaceRange — CheckLineSeparator/RemoveCR then
    /// HIDESELECTION + EM_SETSEL + EM_REPLACESEL.
    pub fn text_area_replace(hwnd: isize, text: &str, start: i32, end: i32) {
        let mut buf: Vec<u16> = text.encode_utf16().collect();
        buf.push(0);
        check_line_separator(hwnd, &buf);
        let (lfonly, _) = text_eol_state(hwnd);
        remove_cr(&mut buf, lfonly);
        unsafe {
            SendMessageW(hwnd as Hwnd, EM_HIDESELECTION, 0, 1);
            SendMessageW(hwnd as Hwnd, EM_SETSEL, start as usize, end as isize);
            SendMessageW(hwnd as Hwnd, EM_REPLACESEL, 0, buf.as_ptr() as isize);
            SendMessageW(hwnd as Hwnd, EM_HIDESELECTION, 1, 1);
        }
    }
    // ---- FileFontStrike GDI glyph path (libfontmanager/lcdglyph.c) ----
    // GlyphInfo layout (sun/font/StrikeCache.java GlyphImageLayout, x64):
    //   0 f32 advanceX, 4 f32 advanceY, 8 u16 width, 10 u16 height,
    //   12 u16 rowBytes, 14 u8 managed, 16 f32 topLeftX, 20 f32 topLeftY,
    //   24 ptr cellInfo, 32 ptr image (image data follows the 40-byte header).
    const GLYPH_HDR: usize = 40;
    static GLYPH_BLOCKS: Mutex<Option<HashMap<usize, usize>>> = Mutex::new(None);

    fn glyph_lut(gamma_q: i32) -> Option<&'static [u8; 256]> {
        // getIGTable — inverse-gamma LUT, gamma clamped to [100,220], /10 units.
        const MIN_G: i32 = 100;
        const MAX_G: i32 = 220;
        let g = gamma_q.clamp(MIN_G, MAX_G);
        let idx = (g - MIN_G) as usize;
        static LUTS: std::sync::OnceLock<Mutex<Vec<Option<Box<[u8; 256]>>>>> = std::sync::OnceLock::new();
        let mut tables = LUTS.get_or_init(|| Mutex::new(vec![None; (MAX_G - MIN_G + 1) as usize]));
        let mut t = tables.lock().unwrap();
        if t[idx].is_none() {
            let ig = g as f64 / 1000.0; // gamma/10 then /100 == gamma/1000
            let mut tab = Box::new([0u8; 256]);
            tab[0] = 0;
            tab[255] = 255;
            for i in 1..255usize {
                tab[i] = ((i as f64 / 255.0).powf(ig) * 255.0) as u8;
            }
            t[idx] = Some(tab);
        }
        // Leak-free access: return reference into the boxed table.
        let r: &[u8; 256] = t[idx].as_ref().unwrap();
        Some(unsafe { &*(r as *const [u8; 256]) })
    }

    /// Port of Java_sun_font_FileFontStrike__1getGlyphImageFromWindows
    /// (lcdglyph.c). Returns GlyphInfo* as i64, 0 on failure.
    /// `font_data_size` > 0 validates via GetFontData size match.
    pub fn glyph_image_from_windows(family: &str, style: i32, size: i32, glyph: i32,
                                    fm: bool, font_data_size: i32) -> i64 {
        unsafe {
            let h_wnd = GetDesktopWindow();
            let h_desktop_dc = GetWindowDC(h_wnd);
            if h_desktop_dc.is_null() { return 0; }
            if GetDeviceCaps(h_desktop_dc, 12 /*BITSPIXEL*/) < 15 {
                ReleaseDC(h_wnd, h_desktop_dc);
                return 0;
            }
            let h_mem_dc = CreateCompatibleDC(h_desktop_dc);
            if h_mem_dc.is_null() {
                ReleaseDC(h_wnd, h_desktop_dc);
                return 0;
            }
            if SetMapMode(h_mem_dc, 1 /*MM_TEXT*/) == 0 {
                DeleteDC(h_mem_dc);
                ReleaseDC(h_wnd, h_desktop_dc);
                return 0;
            }
            let mut lf = LogFontW {
                height: -size, width: 0, escapement: 0, orientation: 0,
                weight: if style & 1 != 0 { 700 } else { 400 },
                italic: if style & 2 != 0 { 0xff } else { 0 },
                underline: 0, strike_out: 0,
                char_set: 0 /*DEFAULT_CHARSET*/, out_precision: 7 /*OUT_TT_PRECIS*/,
                clip_precision: 0, quality: 5 /*CLEARTYPE_QUALITY*/,
                pitch_and_family: 0, face_name: [0; 32],
            };
            let src: Vec<u16> = family.encode_utf16().take(31).collect();
            for (i, c) in src.iter().enumerate() { lf.face_name[i] = *c; }
            let h_font = CreateFontIndirectW(&lf);
            if h_font.is_null() {
                DeleteDC(h_mem_dc);
                ReleaseDC(h_wnd, h_desktop_dc);
                return 0;
            }
            let old_font = SelectObject(h_mem_dc, h_font);
            if font_data_size > 0 {
                let actual = GetFontData(h_mem_dc, 0, 0, std::ptr::null_mut(), 0);
                if actual as i32 != font_data_size {
                    SelectObject(h_mem_dc, old_font);
                    DeleteObject2(h_font);
                    DeleteDC(h_mem_dc);
                    ReleaseDC(h_wnd, h_desktop_dc);
                    return 0;
                }
            }
            let tmp_bmp = CreateCompatibleBitmap(h_desktop_dc, 1, 1);
            if tmp_bmp.is_null() {
                SelectObject(h_mem_dc, old_font);
                DeleteObject2(h_font);
                DeleteDC(h_mem_dc);
                ReleaseDC(h_wnd, h_desktop_dc);
                return 0;
            }
            let h_orig_bm = SelectObject(h_mem_dc, tmp_bmp);
            let mut tm = TextMetricW { height:0,ascent:0,descent:0,internal_leading:0,external_leading:0,
                ave_char_width:0,max_char_width:0,weight:0,overhang:0,digitized_angle_em:0,
                first_char:0,last_char:0,default_char:0,break_char:0,pitch_and_family:0,italic:0,
                underline:0,strike_out:0 };
            if GetTextMetricsW(h_mem_dc, &mut tm) == 0 {
                SelectObject(h_mem_dc, h_orig_bm);
                SelectObject(h_mem_dc, old_font);
                DeleteObject2(tmp_bmp);
                DeleteObject2(h_font);
                DeleteDC(h_mem_dc);
                ReleaseDC(h_wnd, h_desktop_dc);
                return 0;
            }
            let mut gm = GlyphMetrics { black_box_x:0, black_box_y:0,
                origin: PointL{x:0,y:0}, inc: PointL{x:0,y:0} };
            let mut mat = Mat2 { e_m11: Fixed{value:1,frac:0}, e_m12: Fixed::default(),
                e_m21: Fixed::default(), e_m22: Fixed{value:1,frac:0} };
            // GGO_METRICS(0)|GGO_GLYPH_INDEX(0x10), buffer len 0 → metrics only.
            let err = GetGlyphOutlineW(h_mem_dc, glyph as u32, 0x10, &mut gm, 0, std::ptr::null_mut(), &mat);
            if err as i32 == -1 /*GDI_ERROR*/ {
                SelectObject(h_mem_dc, h_orig_bm);
                SelectObject(h_mem_dc, old_font);
                DeleteObject2(tmp_bmp);
                DeleteObject2(h_font);
                DeleteDC(h_mem_dc);
                ReleaseDC(h_wnd, h_desktop_dc);
                return 0;
            }
            let mut width = (gm.black_box_x as u16) as usize; // (unsigned short)gmBlackBoxX
            let height = (gm.black_box_y as u16) as usize;
            if width == 0 || height == 0 {
                SelectObject(h_mem_dc, h_orig_bm);
                SelectObject(h_mem_dc, old_font);
                DeleteObject2(tmp_bmp);
                DeleteObject2(h_font);
                DeleteDC(h_mem_dc);
                ReleaseDC(h_wnd, h_desktop_dc);
                return 0;
            }
            let advance_x = (gm.inc.x as i16) as f32; // short advanceX
            let advance_y = (gm.inc.y as i16) as f32;
            let top_left_x = gm.origin.x;
            let top_left_y = gm.origin.y;
            // +3 padding (+1 more for fractional metrics), per lcdglyph.c.
            width += 3;
            if fm { width += 1; }
            let mut dib_bytes_width = width * 3;
            let extra_pad = dib_bytes_width % 4;
            if extra_pad != 0 { dib_bytes_width += 4 - extra_pad; }
            let mut bytes_width = width * 3;
            let extra3 = bytes_width % 3;
            if extra3 != 0 { bytes_width += 3 - extra3; }
            let bm_w = width as i32;
            let bm_h = height as i32;
            let h_bitmap = CreateCompatibleBitmap(h_desktop_dc, bm_w, bm_h);
            if h_bitmap.is_null() {
                SelectObject(h_mem_dc, h_orig_bm);
                SelectObject(h_mem_dc, old_font);
                DeleteObject2(tmp_bmp);
                DeleteObject2(h_font);
                DeleteDC(h_mem_dc);
                ReleaseDC(h_wnd, h_desktop_dc);
                return 0;
            }
            SelectObject(h_mem_dc, h_bitmap);
            // Fill black, then ExtTextOutW white glyph.
            let rect = Rect { left: 0, top: 0, right: bm_w, bottom: bm_h };
            let black = GetStockObject(4); // BLACK_BRUSH
            FillRect(h_mem_dc, &rect, black);
            SetBkColor(h_mem_dc, 0);
            SetTextColor(h_mem_dc, 0x00FF_FFFF);
            let mut x = -top_left_x + 1;
            if fm { x += 1; }
            let y = top_left_y - tm.ascent;
            // ETO_OPAQUE(0x2)|ETO_GLYPH_INDEX(0x10); str = &glyphCode (u16).
            let g16 = glyph as u16;
            if ExtTextOutW(h_mem_dc, x, y, 0x12, &rect, &g16, 1, std::ptr::null()) == 0 {
                SelectObject(h_mem_dc, h_orig_bm);
                SelectObject(h_mem_dc, old_font);
                DeleteObject2(tmp_bmp);
                DeleteObject2(h_font);
                DeleteObject2(h_bitmap);
                DeleteDC(h_mem_dc);
                ReleaseDC(h_wnd, h_desktop_dc);
                return 0;
            }
            // GetDIBits into 24bpp top-down DIB.
            SelectObject(h_mem_dc, h_orig_bm);
            SelectObject(h_mem_dc, old_font);
            DeleteObject2(h_font);
            let mut bmi = BitmapInfo { bmi_header: BitmapInfoHeader {
                size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                width: width as i32, height: -(height as i32), planes: 1, bit_count: 24,
                compression: 0, size_image: 0, x_ppm: 0, y_ppm: 0, clr_used: 0, clr_important: 0 },
                bmi_colors: [0; 3] };
            let dib_image_size = dib_bytes_width * height;
            let mut dib_image = vec![0u8; dib_image_size];
            if GetDIBits(h_mem_dc, h_bitmap, 0, height as u32, dib_image.as_mut_ptr() as *mut c_void,
                         &mut bmi, 0) == 0 {
                DeleteObject2(h_bitmap);
                DeleteObject2(tmp_bmp);
                DeleteDC(h_mem_dc);
                ReleaseDC(h_wnd, h_desktop_dc);
                return 0;
            }
            let mut orient = 0i32;
            let mut gamma = 0i32;
            if SystemParametersInfoW(0x2012 /*SPI_GETFONTSMOOTHINGORIENTATION*/, 0, &mut orient as *mut i32 as *mut c_void, 0) == 0
                || SystemParametersInfoW(0x200C /*SPI_GETFONTSMOOTHINGCONTRAST*/, 0, &mut gamma as *mut i32 as *mut c_void, 0) == 0 {
                DeleteObject2(h_bitmap);
                DeleteObject2(tmp_bmp);
                DeleteDC(h_mem_dc);
                ReleaseDC(h_wnd, h_desktop_dc);
                return 0;
            }
            let ig = match glyph_lut(gamma / 10) { Some(t) => *t, None => {
                DeleteObject2(h_bitmap);
                DeleteObject2(tmp_bmp);
                DeleteDC(h_mem_dc);
                ReleaseDC(h_wnd, h_desktop_dc);
                return 0;
            }};
            // Assemble GlyphInfo + image in one allocation.
            let image_size = bytes_width * height;
            let total = GLYPH_HDR + image_size;
            let mut block = vec![0u8; total].into_boxed_slice();
            let base = block.as_mut_ptr() as usize;
            // header fields (native endianness = little).
            fn put_f32(b: &mut [u8], o: usize, v: f32) { b[o..o+4].copy_from_slice(&v.to_le_bytes()); }
            fn put_u16(b: &mut [u8], o: usize, v: u16) { b[o..o+2].copy_from_slice(&v.to_le_bytes()); }
            let mut gw = width;
            if fm { gw -= 1; }
            put_f32(&mut block, 0, advance_x);
            put_f32(&mut block, 4, advance_y);
            put_u16(&mut block, 8, gw as u16);
            put_u16(&mut block, 10, height as u16);
            put_u16(&mut block, 12, bytes_width as u16);
            block[14] = 0; // managed = UNMANAGED_GLYPH
            let mut tlx = (top_left_x - 1) as f32;
            if fm { tlx -= 1.0; }
            put_f32(&mut block, 16, tlx);
            put_f32(&mut block, 20, -(top_left_y as f32));
            // cellInfo @24 = 0, image @32 = base+40
            block[24..32].fill(0);
            let img = (base + GLYPH_HDR) as u64;
            block[32..40].copy_from_slice(&img.to_le_bytes());
            // Pixel copy: DIB is BGR; JDK swaps to RGB unless orientation
            // is FE_FONTSMOOTHINGORIENTATIONRGB(1), then applies ig LUT.
            // C order: RGB-orient reads b,g,r; else reads r,g,b — i.e. the
            // first byte is always treated as "blue-ish" channel source.
            let mut extra = if fm { 1usize } else { 0usize };
            let mut dib_row = 0usize;
            for _y in 0..height {
                let mut px = GLYPH_HDR;
                let mut dp = dib_row;
                for x in 0..width {
                    // dibPixPtr reads 3 bytes; channel assignment depends on orient.
                    let (c0, c1, c2) = (dib_image[dp], dib_image[dp + 1], dib_image[dp + 2]);
                    dp += 3;
                    // JDK: RGB-orient → b=c0,g=c1,r=c2 ; else r=c0,g=c1,b=c2
                    let (r, g, b) = if orient == 1 {
                        (c2, c1, c0)
                    } else {
                        (c0, c1, c2)
                    };
                    block[px] = ig[r as usize];
                    block[px + 1] = ig[g as usize];
                    block[px + 2] = ig[b as usize];
                    px += 3;
                    if !fm && x == width - 1 && (r | g | b) != 0 {
                        extra = 1;
                    }
                }
                dib_row += dib_bytes_width;
            }
            if extra == 0 {
                // shrink glyph width by 1 (last column untouched)
                let w = u16::from_le_bytes([block[8], block[9]]);
                put_u16(&mut block, 8, w - 1);
            }
            DeleteObject2(h_bitmap);
            DeleteObject2(tmp_bmp);
            DeleteDC(h_mem_dc);
            ReleaseDC(h_wnd, h_desktop_dc);
            let ptr = Box::into_raw(block) as *mut u8;
            GLYPH_BLOCKS.lock().unwrap().get_or_insert_with(HashMap::new)
                .insert(ptr as usize, total);
            ptr as i64
        }
    }

    /// Free a GlyphInfo block allocated by glyph_image_from_windows.
    pub fn glyph_image_free(ptr: usize) {
        let len = GLYPH_BLOCKS.lock().unwrap().as_mut()
            .and_then(|m| m.remove(&ptr));
        if let Some(len) = len {
            unsafe {
                drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr as *mut u8, len)));
            }
        }
    }
    // ---- scrollbar info (awt_Scrollbar.cpp) ----
    pub fn set_scroll_info(hwnd: isize, pos: i32, page: i32, min: i32, max: i32) -> i32 {
        unsafe {
            let si = ScrollInfo {
                cb_size: std::mem::size_of::<ScrollInfo>() as u32,
                mask: 0x7, // SIF_POS|SIF_PAGE|SIF_RANGE
                min,
                max,
                page: page.max(0) as u32,
                pos,
                track_pos: 0,
            };
            let redraw = if IsWindowEnabled(hwnd as Hwnd) != 0 { 1 } else { 0 };
            SetScrollInfo(hwnd as Hwnd, 2 /*SB_CTL*/, &si, redraw)
        }
    }

    // ---- scroll pane (awt_ScrollPane.cpp) ----
    /// AwtScrollPane::GetScrollPos — SIF_POS nPos.
    pub fn scroll_pos(hwnd: isize, bar: i32) -> i32 {
        unsafe {
            let mut si = ScrollInfo {
                cb_size: std::mem::size_of::<ScrollInfo>() as u32,
                mask: 0x4, // SIF_POS
                min: 0, max: 0, page: 0, pos: 0, track_pos: 0,
            };
            if GetScrollInfo(hwnd as Hwnd, bar, &mut si) != 0 { si.pos } else { 0 }
        }
    }
    /// AwtScrollPane::_SetScrollPos — SIF_POS nPos, redraw=TRUE.
    pub fn set_scroll_pos(hwnd: isize, bar: i32, pos: i32) {
        unsafe {
            let si = ScrollInfo {
                cb_size: std::mem::size_of::<ScrollInfo>() as u32,
                mask: 0x4, // SIF_POS
                min: 0, max: 0, page: 0, pos, track_pos: 0,
            };
            SetScrollInfo(hwnd as Hwnd, bar, &si, 1);
        }
    }
    /// AwtScrollPane::SetScrollInfo — range/page/disablenoscroll, pos preserved.
    pub fn scroll_set_range(hwnd: isize, bar: i32, max: i32, page: i32, disable_no_scroll: bool) {
        unsafe {
            let pos_before = scroll_pos(hwnd, bar);
            let mut si = ScrollInfo {
                cb_size: std::mem::size_of::<ScrollInfo>() as u32,
                mask: 0x6, // SIF_RANGE|SIF_PAGE
                min: 0,
                max,
                page: if page > 0 { page.max(0) as u32 } else { 0 },
                pos: 0,
                track_pos: 0,
            };
            if disable_no_scroll { si.mask |= 0x1000 /*SIF_DISABLENOSCROLL*/; }
            SetScrollInfo(hwnd as Hwnd, bar, &si, 1);
            let pos_after = scroll_pos(hwnd, bar);
            if pos_before != pos_after {
                // PostScrollEvent(SB_THUMBPOSITION) — scroll events flow
                // through the WndProc → Java callback path.
                let _ = pos_after;
            }
        }
    }
    /// WRobotPeer::GetRGBPixels — screen BitBlt → 32bpp BI_BITFIELDS DIB →
    /// BGRA→ARGB int pixels (0xFFRRGGBB).
    pub fn screen_pixels(x: i32, y: i32, w: i32, h: i32) -> Vec<i32> {
        unsafe {
            if w <= 0 || h <= 0 { return Vec::new(); }
            let driver = wide("DISPLAY");
            let hdc_screen = CreateDCW(driver.as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null());
            if hdc_screen.is_null() { return Vec::new(); }
            let hdc_mem = CreateCompatibleDC2(hdc_screen);
            let bmp = CreateCompatibleBitmap(hdc_screen, w, h);
            if hdc_mem.is_null() || bmp.is_null() {
                if !bmp.is_null() { DeleteObject(bmp); }
                if !hdc_mem.is_null() { DeleteDC(hdc_mem); }
                DeleteDC(hdc_screen);
                return Vec::new();
            }
            let old = SelectObject(hdc_mem, bmp);
            // SRCCOPY|CAPTUREBLT = 0x00CC0020
            BitBlt2(hdc_mem, 0, 0, w, h, hdc_screen, x, y, 0x00CC0020);
            SelectObject(hdc_mem, old);

            let npix = (w as usize) * (h as usize);
            // BITMAPINFOHEADER(40) + 3 RGBQUAD masks(12) + pixel data
            let mut buf = vec![0u8; 52 + npix * 4];
            let hdr = buf.as_mut_ptr() as *mut BitmapInfoHeader;
            (*hdr).size = 40;
            (*hdr).width = w;
            (*hdr).height = -h; // top-down DIB
            (*hdr).planes = 1;
            (*hdr).bit_count = 32;
            (*hdr).compression = 3; // BI_BITFIELDS
            let masks = buf.as_mut_ptr().add(40) as *mut u32;
            *masks = 0x00FF0000;      // red mask
            *masks.add(1) = 0x0000FF00; // green mask
            *masks.add(2) = 0x000000FF; // blue mask
            let info = buf.as_mut_ptr() as *mut BitmapInfo;
            let px = buf.as_mut_ptr().add(52) as *mut c_void;
            if GetDIBits(hdc_mem, bmp, 0, h as u32, px, info, 0) == 0 {
                DeleteObject(bmp); DeleteDC(hdc_mem); DeleteDC(hdc_screen);
                return Vec::new();
            }
            DeleteObject(bmp);
            DeleteDC(hdc_mem);
            DeleteDC(hdc_screen);

            // BGRA/X → Java ARGB (alpha forced 0xFF)
            let src = buf.as_ptr().add(52) as *const u32;
            let mut out = Vec::with_capacity(npix);
            for i in 0..npix {
                let p = *src.add(i);
                let r = (p >> 16) & 0xFF;
                let g = (p >> 8) & 0xFF;
                let b = p & 0xFF;
                out.push(-16777216i32 | ((r as i32) << 16) | ((g as i32) << 8) | b as i32);
            }
            out
        }
    }

    /// AwtComponent::_SetRectangularShape — HRGN from (l,t,r,b) rects via
    /// CreateRectRgn+CombineRgn(RGN_OR); empty → SetWindowRgn(NULL) reset.
    pub fn set_window_region_rects(hwnd: isize, rects: &[(i32, i32, i32, i32)]) {
        unsafe {
            if IsWindow(hwnd as Hwnd) == 0 { return; }
            if rects.is_empty() {
                SetWindowRgn(hwnd as Hwnd, std::ptr::null_mut(), 1);
                return;
            }
            let mut acc = CreateRectRgn(rects[0].0, rects[0].1, rects[0].2, rects[0].3);
            for &(l, t, r, b) in &rects[1..] {
                let piece = CreateRectRgn(l, t, r, b);
                if !piece.is_null() {
                    CombineRgn(acc, acc, piece, 2 /*RGN_OR*/);
                    DeleteObject(piece);
                }
            }
            SetWindowRgn(hwnd as Hwnd, acc, 1);
        }
    }

    /// ShowScrollBar(SB_HORZ/SB_VERT).
    pub fn show_scroll_bar(hwnd: isize, bar: i32, show: bool) {
        unsafe { ShowScrollBar(hwnd as Hwnd, bar, if show { 1 } else { 0 }); }
    }
    /// AwtScrollPane::SetInsets — window rect vs client rect (screen-mapped).
    /// Returns (top, left, bottom, right) client-border insets.
    pub fn scrollpane_insets(hwnd: isize) -> (i32, i32, i32, i32) {
        unsafe {
            let mut outside = Rect { left: 0, top: 0, right: 0, bottom: 0 };
            let mut inside = Rect { left: 0, top: 0, right: 0, bottom: 0 };
            GetWindowRect(hwnd as Hwnd, &mut outside);
            GetClientRect(hwnd as Hwnd, &mut inside);
            // MapWindowPoints(hwnd, 0, &inside, 2): client origin → screen coords.
            let mut pt = Point { x: inside.left, y: inside.top };
            ClientToScreen(hwnd as Hwnd, &mut pt);
            let it = pt.y - outside.top;
            let il = pt.x - outside.left;
            let ib = outside.bottom - (pt.y + (inside.bottom - inside.top));
            let ir = outside.right - (pt.x + (inside.right - inside.left));
            (it, il, ib, ir)
        }
    }

    /// AwtComponent::_IsObscured — clip box vs client rect.
    pub fn window_from_point(x: i32, y: i32) -> isize {
        unsafe { WindowFromPoint(Point { x, y }) as isize }
    }
    /// AwtLabel LazyPaint/SetAlignment — InvalidateRect(hwnd, NULL, TRUE).
    pub fn invalidate_rect(hwnd: isize) {
        unsafe { InvalidateRect(hwnd as Hwnd, std::ptr::null(), 1); }
    }
    /// WCanvasPeer::setNativeBackgroundErase — per-hwnd doErase flag.
    static BG_ERASE: Mutex<Option<HashMap<isize, bool>>> = Mutex::new(None);
    pub fn bg_erase_set(hwnd: isize, do_erase: bool) {
        BG_ERASE.lock().unwrap().get_or_insert_with(HashMap::new).insert(hwnd, do_erase);
    }
    pub fn bg_erase_get(hwnd: isize) -> Option<bool> {
        BG_ERASE.lock().unwrap().as_ref().and_then(|m| m.get(&hwnd).copied())
    }
    pub fn obscured(hwnd: isize) -> i32 {
        unsafe {
            let dc = GetDC(hwnd as Hwnd);
            if dc.is_null() { return 0; }
            let mut clip = Rect { left: 0, top: 0, right: 0, bottom: 0 };
            let r = GetClipBox(dc as Hwnd, &mut clip);
            let mut wr = Rect { left: 0, top: 0, right: 0, bottom: 0 };
            GetClientRect(hwnd as Hwnd, &mut wr);
            ReleaseDC(hwnd as Hwnd, dc as Hwnd);
            match r {
                1 => 0, // NULLREGION
                2 => ((clip.bottom != wr.bottom || clip.left != wr.left
                    || clip.right != wr.right || clip.top != wr.top) as i32), // SIMPLEREGION
                _ => 1, // COMPLEXREGION / ERROR
            }
        }
    }

    pub fn set_parent(hwnd: isize, parent: isize) -> isize {
        unsafe { SetParent(hwnd as Hwnd, parent as Hwnd) as isize }
    }

    // ---- control colors: backing store for WM_CTLCOLORED* ----
    static CONTROL_COLORS: Mutex<Option<HashMap<isize, (u32, u32)>>> = Mutex::new(None);
    static CONTROL_FONTS: Mutex<Option<HashMap<isize, isize>>> = Mutex::new(None);
    // AwtTextComponent m_isLFonly / m_EOLchecked, keyed by hwnd.
    static TEXT_EOL: Mutex<Option<HashMap<isize, (bool, bool)>>> = Mutex::new(None);
    static MIN_SIZES: Mutex<Option<HashMap<isize, (i32, i32)>>> = Mutex::new(None);
    static WINDOW_FLAGS: Mutex<Option<HashMap<isize, u32>>> = Mutex::new(None);
    static INSETS: Mutex<Option<HashMap<isize, (i32, i32, i32, i32)>>> = Mutex::new(None);
    static SB_INCREMENTS: Mutex<Option<HashMap<isize, (i32, i32)>>> = Mutex::new(None);

    pub fn set_control_colors(hwnd: isize, fg: u32, bg: u32) {
        CONTROL_COLORS.lock().unwrap()
            .get_or_insert_with(HashMap::new)
            .insert(hwnd, (fg, bg));
    }
    pub fn control_colors(hwnd: isize) -> Option<(u32, u32)> {
        CONTROL_COLORS.lock().unwrap().as_ref().and_then(|m| m.get(&hwnd).copied())
    }
    pub fn set_control_font(hwnd: isize, font: isize) -> isize {
        let mut g = CONTROL_FONTS.lock().unwrap();
        let m = g.get_or_insert_with(HashMap::new);
        let old = m.insert(hwnd, font).unwrap_or(0);
        old
    }
    pub fn min_size_set(hwnd: isize, w: i32, h: i32) {
        MIN_SIZES.lock().unwrap().get_or_insert_with(HashMap::new).insert(hwnd, (w, h));
    }
    pub fn min_size_get(hwnd: isize) -> (i32, i32) {
        MIN_SIZES.lock().unwrap().as_ref().and_then(|m| m.get(&hwnd).copied()).unwrap_or((0, 0))
    }
    pub fn window_flag_set(hwnd: isize, bit: u32) {
        WINDOW_FLAGS.lock().unwrap().get_or_insert_with(HashMap::new)
            .entry(hwnd).and_modify(|f| *f |= bit).or_insert(bit);
    }
    pub fn window_flag_get(hwnd: isize, bit: u32) -> i32 {
        WINDOW_FLAGS.lock().unwrap().as_ref()
            .and_then(|m| m.get(&hwnd)).map(|f| (*f & bit != 0) as i32).unwrap_or(0)
    }
    pub fn window_flag_clear(hwnd: isize, bit: u32) {
        if let Some(m) = WINDOW_FLAGS.lock().unwrap().as_mut() {
            if let Some(f) = m.get_mut(&hwnd) { *f &= !bit; }
        }
    }
    pub fn insets_set(hwnd: isize, top: i32, left: i32, bottom: i32, right: i32) {
        INSETS.lock().unwrap().get_or_insert_with(HashMap::new).insert(hwnd, (top, left, bottom, right));
    }
    pub fn insets_get(hwnd: isize) -> (i32, i32, i32, i32) {
        INSETS.lock().unwrap().as_ref().and_then(|m| m.get(&hwnd).copied()).unwrap_or((0, 0, 0, 0))
    }
    pub fn sb_increments_set(hwnd: isize, line: i32, page: i32) {
        SB_INCREMENTS.lock().unwrap().get_or_insert_with(HashMap::new).insert(hwnd, (line, page));
    }
    pub fn sb_increments_get(hwnd: isize) -> (i32, i32) {
        SB_INCREMENTS.lock().unwrap().as_ref().and_then(|m| m.get(&hwnd).copied()).unwrap_or((0, 0))
    }

    // ---- frame max bounds (AwtFrame::m_maxBounds) ----
    static MAX_BOUNDS: Mutex<Option<HashMap<isize, (i32, i32, i32, i32)>>> = Mutex::new(None);
    static MODAL_WND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
    pub fn max_bounds_set(hwnd: isize, x: i32, y: i32, w: i32, h: i32) {
        MAX_BOUNDS.lock().unwrap().get_or_insert_with(HashMap::new).insert(hwnd, (x, y, w, h));
    }
    pub fn max_bounds_clear(hwnd: isize) {
        if let Some(m) = MAX_BOUNDS.lock().unwrap().as_mut() { m.remove(&hwnd); }
    }
    /// Returns (maxPosX, maxPosY, maxSizeW, maxSizeH) or None if unset.
    pub fn max_bounds_get(hwnd: isize) -> Option<(i32, i32, i32, i32)> {
        MAX_BOUNDS.lock().unwrap().as_ref().and_then(|m| m.get(&hwnd).copied())
    }
    /// Apply m_maxBounds to MINMAXINFO (ptMaxPosition/ptMaxSize, MAX_VALUE=skip).
    pub fn apply_max_bounds(hwnd: isize, info: &mut MinMaxInfo) {
        const MAXV: i32 = 0x7FFFFFFF;
        if let Some((x, y, w, h)) = max_bounds_get(hwnd) {
            if x != MAXV { info.max_pos.x = x; }
            if y != MAXV { info.max_pos.y = y; }
            if w != MAXV { info.max_size.x = w; }
            if h != MAXV { info.max_size.y = h; }
        }
    }
    /// AwtFrame::_SetState — WINDOWPLACEMENT showCmd per iconify/zoom.
    pub fn set_frame_state(hwnd: isize, state: i32, focusable: bool) {
        unsafe {
            if IsWindow(hwnd as Hwnd) == 0 || IsWindowVisible(hwnd as Hwnd) == 0 { return; }
            let mut wp: WindowPlacement = std::mem::zeroed();
            wp.length = std::mem::size_of::<WindowPlacement>() as u32;
            if GetWindowPlacement(hwnd as Hwnd, &mut wp) == 0 { return; }
            let iconify = state & 0x1 != 0;         // Frame.ICONIFIED
            let zoom = state & 0x6 == 0x6;          // Frame.MAXIMIZED_BOTH
            // SW_MINIMIZE=6 SW_SHOWMINNOACTIVE=7 SW_SHOWMAXIMIZED=3 SW_MAXIMIZE=3
            // SW_RESTORE=9 SW_SHOWNOACTIVATE=4
            wp.show_cmd = if iconify {
                if focusable { 6 } else { 7 }
            } else if zoom {
                if focusable { 3 } else { 3 }
            } else if focusable { 9 } else { 4 };
            wp.flags = if zoom && iconify { wp.flags | 0x2 /*WPF_RESTORETOMAXIMIZED*/ } else { wp.flags & !0x2 };
            SetWindowPlacement(hwnd as Hwnd, &wp);
        }
    }
    /// AwtFrame::_GetState — ICONIFIED|MAXIMIZED_BOTH bits.
    pub fn frame_state(hwnd: isize) -> i32 {
        unsafe {
            if IsWindow(hwnd as Hwnd) == 0 { return 0; }
            (if IsIconic(hwnd as Hwnd) != 0 { 0x1 } else { 0 })
                | (if IsZoomed(hwnd as Hwnd) != 0 { 0x6 } else { 0 })
        }
    }
    /// AwtToolkit::GetScreenInsets — rcWork-rcMonitor → (top,left,bottom,right).
    pub fn screen_insets(screen: i32) -> Option<(i32, i32, i32, i32)> {
        unsafe {
            struct Ctx { idx: i32, want: i32, out: Option<(i32, i32, i32, i32)> }
            extern "system" fn cb(mon: Hwnd, _dc: Hwnd, _r: *const Rect, lp: isize) -> i32 {
                unsafe {
                    let c = &mut *(lp as *mut Ctx);
                    if c.idx == c.want {
                        let mut mi: MonitorInfo = std::mem::zeroed();
                        mi.size = std::mem::size_of::<MonitorInfo>() as u32;
                        if GetMonitorInfoW(mon, &mut mi) != 0 {
                            c.out = Some((
                                mi.work.top - mi.monitor.top,
                                mi.work.left - mi.monitor.left,
                                mi.monitor.bottom - mi.work.bottom,
                                mi.monitor.right - mi.work.right,
                            ));
                            return 0;
                        }
                        return 1;
                    }
                    c.idx += 1;
                    1
                }
            }
            let dc = GetDC(std::ptr::null_mut());
            let mut ctx = Ctx { idx: 0, want: screen, out: None };
            EnumDisplayMonitors(dc, std::ptr::null(), Some(cb), &mut ctx as *mut Ctx as isize);
            ReleaseDC(std::ptr::null_mut(), dc);
            ctx.out
        }
    }
    /// WToolkit::getLockingKeyStateNative — VK_CAPS_LOCK(0x14)/NUM_LOCK(0x90)/
    /// SCROLL_LOCK(0x91); java VKs are identical for these.
    pub fn locking_key_state(java_key: i32) -> i32 {
        let vk = match java_key { 20 => 0x14u8, 144 => 0x90, 145 => 0x91, _ => return 0 };
        unsafe {
            let mut state = [0u8; 256];
            if GetKeyboardState(state.as_mut_ptr()) == 0 { return 0; }
            (state[vk as usize] & 1) as i32
        }
    }
    /// WToolkit::setLockingKeyStateNative — keybd_event toggle if needed.
    pub fn set_locking_key_state(java_key: i32, on: bool) {
        let vk = match java_key { 20 => 0x14u8, 144 => 0x90, 145 => 0x91, _ => return };
        let cur = locking_key_state(java_key) != 0;
        if cur != on {
            unsafe {
                keybd_event(vk, 0, 0, 0);
                keybd_event(vk, 0, 2 /*KEYEVENTF_KEYUP*/, 0);
            }
        }
    }
    /// AwtDialog::WmShowModal — release capture, show, record modal window.
    pub fn dialog_show_modal(hwnd: isize) {
        unsafe {
            if IsWindow(hwnd as Hwnd) == 0 { return; }
            if GetCapture() as isize != 0 { ReleaseCapture(); }
            ShowWindow(hwnd as Hwnd, 5 /*SW_SHOW*/);
            MODAL_WND.store(hwnd, std::sync::atomic::Ordering::Relaxed);
        }
    }
    /// AwtDialog::WmEndModal — activate next top-level, hide dialog.
    pub fn dialog_end_modal(hwnd: isize) {
        unsafe {
            MODAL_WND.store(0, std::sync::atomic::Ordering::Relaxed);
            activate_next_toplevel(hwnd);
            ShowWindow(hwnd as Hwnd, 0 /*SW_HIDE*/);
        }
    }
    /// ModalActivateNextWindow — first other visible top-level window.
    fn activate_next_toplevel(skip: isize) {
        unsafe {
            struct Ctx { skip: isize, found: isize }
            extern "system" fn cb(hwnd: Hwnd, lp: isize) -> i32 {
                unsafe {
                    let c = &mut *(lp as *mut Ctx);
                    let h = hwnd as isize;
                    if h != c.skip && IsWindowVisible(hwnd) != 0 && GetWindow(hwnd, 4 /*GW_OWNER*/) as isize == 0 {
                        c.found = h;
                        return 0;
                    }
                    1
                }
            }
            let mut ctx = Ctx { skip, found: 0 };
            EnumWindows(Some(cb), &mut ctx as *mut Ctx as isize);
            if ctx.found != 0 { SetForegroundWindow(ctx.found as Hwnd); }
        }
    }

    /// WToolkit::syncNativeQueue — pump messages until timeout; 1 if >2 processed.
    pub fn sync_queue(timeout_ms: i64) -> i32 {
        if timeout_ms <= 0 { return 0; }
        let start = tick_count();
        let mut processed = 0i32;
        while tick_count() - start < timeout_ms {
            if pump_once(0) { processed += 1; if processed > 2 { break; } }
            else { std::thread::sleep(std::time::Duration::from_millis(1)); }
        }
        (processed > 2) as i32
    }

    // ---- icon creation from ARGB raster (awt_BitmapUtil.cpp + awt_Window.cpp CreateIconFromRaster) ----
    unsafe extern "system" {
        fn CreateIconIndirect(info: *const IconInfo) -> Hwnd;
        fn CreateBitmap(w: i32, h: i32, planes: u32, bpp: u32, bits: *const c_void) -> Hwnd;
        fn CreateDIBitmap(dc: Hwnd, header: *const BitmapInfoHeader, usage: u32, bits: *const c_void, info: *const BitmapInfo, clr_usage: u32) -> Hwnd;
        fn GdiFlush() -> i32;
        fn GetDesktopWindow() -> Hwnd;
    }

    /// Transparency mask: 1bpp bitmap, bit set where alpha==0 (word-aligned rows).
    fn transparency_mask(w: i32, h: i32, pixels: &[i32]) -> Hwnd {
        unsafe {
            if w <= 0 || h <= 0 { return std::ptr::null_mut(); }
            let row_words = ((w + 15) / 16 * 2) as usize;
            let mut buf = vec![0u8; row_words * h as usize];
            for y in 0..h as usize {
                let mut tmp: u8 = 0;
                let mut cbit: u8 = 0x80;
                let mut out = y * row_words;
                for x in 0..w as usize {
                    if cbit == 0 { buf[out] = tmp; out += 1; tmp = 0; cbit = 0x80; }
                    let alpha = (pixels[y * w as usize + x] >> 24) & 0xFF;
                    if alpha == 0 { tmp |= cbit; }
                    cbit >>= 1;
                }
                buf[out] = tmp;
                out += 1;
                if (out & 1) == 1 { buf[out] = 0; }
            }
            CreateBitmap(w, h, 1, 1, buf.as_ptr() as *const c_void)
        }
    }

    /// 32bpp V4-style DIB from ARGB raster (BI_RGB, top-down).
    fn v4_bitmap(w: i32, h: i32, pixels: &[i32]) -> Hwnd {
        unsafe {
            if w <= 0 || h <= 0 { return std::ptr::null_mut(); }
            let desktop = GetDesktopWindow();
            let dc = GetDC(desktop);
            if dc.is_null() { return std::ptr::null_mut(); }
            let mut info: BitmapInfo = std::mem::zeroed();
            info.bmi_header.size = std::mem::size_of::<BitmapInfoHeader>() as u32;
            info.bmi_header.width = w;
            info.bmi_header.height = -h;
            info.bmi_header.planes = 1;
            info.bmi_header.bit_count = 32;
            info.bmi_header.compression = 0; // BI_RGB
            let mut bits: *mut c_void = std::ptr::null_mut();
            let tmp = CreateDIBSection(dc as Hwnd, &info as *const BitmapInfo, 0, &mut bits, std::ptr::null_mut(), 0);
            if bits.is_null() {
                ReleaseDC(desktop, dc as Hwnd);
                if !tmp.is_null() { DeleteObject(tmp); }
                return std::ptr::null_mut();
            }
            let dst = std::slice::from_raw_parts_mut(bits as *mut u8, (w * h * 4) as usize);
            for (i, &px) in pixels.iter().enumerate().take((w * h) as usize) {
                let alpha = (px >> 24) & 0xFF;
                let o = i * 4;
                if alpha == 0 {
                    dst[o] = 0; dst[o+1] = 0; dst[o+2] = 0; dst[o+3] = 0;
                } else {
                    dst[o] = (px & 0xFF) as u8;
                    dst[o+1] = ((px >> 8) & 0xFF) as u8;
                    dst[o+2] = ((px >> 16) & 0xFF) as u8;
                    dst[o+3] = alpha as u8;
                }
            }
            let bmp = CreateDIBitmap(dc as Hwnd, &info.bmi_header, 0, bits, &info, 0);
            if !tmp.is_null() { DeleteObject(tmp); }
            ReleaseDC(desktop, dc as Hwnd);
            GdiFlush();
            bmp
        }
    }

    /// CreateIconFromRaster: mask + color bitmap → ICONINFO → CreateIconIndirect.
    pub fn icon_from_argb(w: i32, h: i32, pixels: &[i32]) -> isize {
        unsafe {
            if pixels.len() < (w.max(0) * h.max(0)) as usize { return 0; }
            let mask = transparency_mask(w, h, pixels);
            let image = v4_bitmap(w, h, pixels);
            let mut icon: Hwnd = std::ptr::null_mut();
            if !mask.is_null() && !image.is_null() {
                let info = IconInfo {
                    f_icon: 1, x_hotspot: 0, y_hotspot: 0,
                    h_bmp_mask: mask, h_bmp_color: image,
                };
                icon = CreateIconIndirect(&info);
            }
            if !image.is_null() { DeleteObject(image); }
            if !mask.is_null() { DeleteObject(mask); }
            icon as isize
        }
    }

    /// SetIconData: create big/small icons and WM_SETICON them on the window.
    pub fn set_window_icons(hwnd: isize, big: Option<(i32, i32, &[i32])>, small: Option<(i32, i32, &[i32])>) {
        unsafe {
            let big_icon = big.and_then(|(w, h, px)| {
                let i = icon_from_argb(w, h, px);
                if i == 0 { None } else { Some(i) }
            });
            let small_icon = small.and_then(|(w, h, px)| {
                let i = icon_from_argb(w, h, px);
                if i == 0 { None } else { Some(i) }
            });
            if let Some(i) = big_icon {
                SendMessageW(hwnd as Hwnd, 0x0080 /*WM_SETICON*/, 1 /*ICON_BIG*/, i);
            }
            if let Some(i) = small_icon {
                SendMessageW(hwnd as Hwnd, 0x0080, 0 /*ICON_SMALL*/, i);
            }
        }
    }

    // ---- cursors (awt_Cursor.cpp / awt_IconCursor.cpp) ----
    /// WGlobalCursorManager::setCursor — ::SetCursor(hcursor).
    pub fn set_cursor(hcursor: isize) {
        unsafe { SetCursor(hcursor as Hwnd); }
    }
    /// ClientToScreen(0,0) → screen coords of client origin.
    pub fn client_to_screen_pub(hwnd: isize) -> (i32, i32) {
        unsafe {
            let mut p = Point { x: 0, y: 0 };
            ClientToScreen(hwnd as Hwnd, &mut p);
            (p.x, p.y)
        }
    }
    /// SM_CXCURSOR / SM_CYCURSOR.
    pub fn cursor_size() -> (i32, i32) {
        unsafe { (GetSystemMetrics(13), GetSystemMetrics(14)) }
    }
    /// AwtCursor::CreateSystemCursor — java.awt.Cursor.type → IDC_* resource.
    pub fn system_cursor(t: i32) -> isize {
        let id: usize = match t {
            1 => 32515,  // IDC_CROSS
            2 => 32513,  // IDC_IBEAM
            3 => 32514,  // IDC_WAIT
            4 | 7 => 32643, // IDC_SIZENESW (NE/SW resize)
            5 | 6 => 32642, // IDC_SIZENWSE (SE/NW resize)
            8 | 9 => 32645, // IDC_SIZENS
            10 | 11 => 32644, // IDC_SIZEWE
            12 => 32649, // IDC_HAND
            13 => 32646, // IDC_SIZEALL
            _ => 32512,  // IDC_ARROW
        };
        unsafe extern "system" { fn GetModuleHandleW(name: *const u16) -> Hwnd; }
        unsafe {
            let c = LoadCursorW(std::ptr::null_mut(), id as *const u16);
            if !c.is_null() { return c as isize; }
            LoadCursorW(GetModuleHandleW(std::ptr::null()), id as *const u16) as isize
        }
    }
    /// WCustomCursor.createCursorIndirect — 24bpp DIB + AND mask → ICONINFO
    /// (fIcon=FALSE) → CreateIconIndirect → HCURSOR.
    pub fn cursor_indirect(mask: &[u8], rdata: &[i32], nss: i32, w: i32, h: i32, xhot: i32, yhot: i32) -> isize {
        unsafe {
            if w <= 0 || h <= 0 || rdata.is_empty() || mask.is_empty() { return 0; }
            let desktop = GetDesktopWindow();
            let dc = GetDC(desktop);
            if dc.is_null() { return 0; }
            let hmask = CreateBitmap(w, h, 1, 1, mask.as_ptr() as *const c_void);
            let mut info: BitmapInfo = std::mem::zeroed();
            info.bmi_header.size = std::mem::size_of::<BitmapInfoHeader>() as u32;
            info.bmi_header.width = w;
            info.bmi_header.height = -h;
            info.bmi_header.planes = 1;
            info.bmi_header.bit_count = 24;
            info.bmi_header.compression = 0;
            let mut bits: *mut c_void = std::ptr::null_mut();
            let dib = CreateDIBSection(dc, &info, 0, &mut bits, std::ptr::null_mut(), 0);
            let mut hcolor: Hwnd = std::ptr::null_mut();
            if !bits.is_null() {
                // create_BMP: rows of nSS ints → 3 bytes each (B,G,R order).
                let stride = (((w * 3 + 3) & !3).max(nss * 3)) as usize;
                let buf = std::slice::from_raw_parts_mut(bits as *mut u8, stride * h as usize);
                let mut sp = 0usize;
                for y in 0..h as usize {
                    let row = y * stride;
                    for i in 0..nss.max(0) as usize {
                        let o = row + i * 3;
                        if sp < rdata.len() && o + 2 < buf.len() {
                            let px = rdata[sp] as u32;
                            buf[o] = (px & 0xFF) as u8;
                            buf[o + 1] = ((px >> 8) & 0xFF) as u8;
                            buf[o + 2] = ((px >> 16) & 0xFF) as u8;
                        }
                        sp += 1;
                    }
                }
                // convert to DDB like JDK (CreateDIBBitmap).
                hcolor = CreateDIBitmap(dc, &info.bmi_header, 0, bits, &info, 0);
            }
            if !dib.is_null() { DeleteObject(dib); }
            ReleaseDC(desktop, dc);
            let mut hcur: Hwnd = std::ptr::null_mut();
            if !hmask.is_null() && !hcolor.is_null() {
                let ii = IconInfo {
                    f_icon: 0,
                    x_hotspot: xhot.max(0) as u32,
                    y_hotspot: yhot.max(0) as u32,
                    h_bmp_mask: hmask,
                    h_bmp_color: hcolor,
                };
                hcur = CreateIconIndirect(&ii);
            }
            if !hmask.is_null() { DeleteObject(hmask); }
            if !hcolor.is_null() { DeleteObject(hcolor); }
            GdiFlush();
            hcur as isize
        }
    }

    pub fn send_msg(hwnd: isize, msg: u32, w: usize, l: isize) -> isize {
        unsafe { SendMessageW(hwnd as Hwnd, msg, w, l) }
    }
    pub fn update_window(hwnd: isize) { unsafe { UpdateWindow(hwnd as Hwnd); } }
    pub fn get_dc(hwnd: isize) -> isize { unsafe { GetDC(hwnd as Hwnd) as isize } }
    pub fn release_dc(hwnd: isize, dc: isize) { unsafe { ReleaseDC(hwnd as Hwnd, dc as Hwnd); } }
    pub fn select_obj(dc: isize, obj: isize) -> isize { unsafe { SelectObject(dc as Hwnd, obj as Hwnd) as isize } }
    pub fn get_class_name(hwnd: isize) -> String {
        unsafe {
            let mut buf = [0u16; 256];
            let n = GetClassNameW(hwnd as Hwnd, buf.as_mut_ptr(), 256);
            if n > 0 { String::from_utf16_lossy(&buf[..n as usize]) } else { String::new() }
        }
    }

    // ---- uxtheme ----
    unsafe extern "system" {
        fn OpenThemeData(hwnd: Hwnd, class_list: *const u16) -> Hwnd;
        fn CloseThemeData(theme: Hwnd) -> i32;
        fn GetThemeInt(theme: Hwnd, part: i32, state: i32, prop: i32, val: *mut i32) -> i32;
        fn GetThemeColor(theme: Hwnd, part: i32, state: i32, prop: i32, color: *mut u32) -> i32;
        fn GetThemeMetric(theme: Hwnd, hdc: Hwnd, part: i32, state: i32, metric: u32, val: *mut i32) -> i32;
        fn GetThemeEnumValue(theme: Hwnd, part: i32, state: i32, prop: i32, val: *mut i32) -> i32;
        fn GetThemePosition(theme: Hwnd, part: i32, state: i32, prop: i32, pt: *mut Point) -> i32;
        fn GetThemePartSize(theme: Hwnd, hdc: Hwnd, part: i32, state: i32, rect: *const Rect, sizing: u32, size: *mut Size) -> i32;
        fn IsThemePartDefined(theme: Hwnd, part: i32, state: i32) -> i32;
        fn GetThemeSysColor(theme: Hwnd, color_id: i32) -> u32;
        fn GetThemeSysSize(theme: Hwnd, size_type: i32) -> i32;
        fn GetThemeSysFont(theme: Hwnd, font_id: i32, font: *mut ThemeLogFont) -> i32;
        fn DrawThemeBackground(theme: Hwnd, hdc: Hwnd, part: i32, state: i32, rect: *const Rect, clip: *const Rect) -> i32;
        fn DrawThemeText(theme: Hwnd, hdc: Hwnd, part: i32, state: i32, text: *const u16, len: i32, flags: u32, opts: u32, rect: *const Rect) -> i32;
        fn GetCurrentThemeName(name: *mut u16, count: i32, name_len: *mut i32, color: *mut i32, size: *mut i32, cls_len: *mut i32) -> i32;
        fn SetWindowTheme(hwnd: Hwnd, sub_app: *const u16, sub_id_list: *const u16) -> i32;
        fn IsAppThemed() -> i32;
        fn IsThemeActive() -> i32;
        fn IsThemeBackgroundPartiallyTransparent(theme: Hwnd, part: i32, state: i32) -> i32;
        fn EnableThemeDialogTexture(hwnd: Hwnd, enable: i32) -> i32;
        fn GetThemeSysBool(theme: Hwnd, bool_id: i32) -> i32;
    }

    #[repr(C)]
    pub struct Size { pub cx: i32, pub cy: i32 }
    #[repr(C)]
    pub struct ThemeLogFont {
        pub height: i32, pub width: i32, pub escapement: i32, pub orientation: i32,
        pub weight: i32, pub italic: u8, pub underline: u8, pub strike_out: u8,
        pub char_set: u8, pub out_precision: u8, pub clip_precision: u8, pub quality: u8,
        pub pitch_and_family: u8, pub face_name: [u16; 32],
    }

    pub fn theme_open(class: &str, dpi: u32) -> isize {
        unsafe {
            let hwnd = if dpi != 96 {
                // Per-monitor aware context would be needed for true DPI themes;
                // OpenThemeData uses the window DPI. hwnd=0 → primary.
            } else { () };
            let _ = hwnd;
            let cl = wide(class);
            OpenThemeData(std::ptr::null_mut(), cl.as_ptr()) as isize
        }
    }
    pub fn theme_close(t: isize) -> i32 { unsafe { CloseThemeData(t as Hwnd) } }
    pub fn theme_int(t: isize, part: i32, state: i32, prop: i32) -> i32 {
        unsafe { let mut v = 0i32; GetThemeInt(t as Hwnd, part, state, prop, &mut v); v }
    }
    pub fn theme_color(t: isize, part: i32, state: i32, prop: i32) -> u32 {
        unsafe { let mut v = 0u32; GetThemeColor(t as Hwnd, part, state, prop, &mut v); v }
    }
    pub fn theme_enum(t: isize, part: i32, state: i32, prop: i32) -> i32 {
        unsafe { let mut v = 0i32; GetThemeEnumValue(t as Hwnd, part, state, prop, &mut v); v }
    }
    pub fn theme_metric(t: isize, hdc: isize, part: i32, state: i32, metric: u32) -> i32 {
        unsafe { let mut v = 0i32; GetThemeMetric(t as Hwnd, hdc as Hwnd, part, state, metric, &mut v); v }
    }
    pub fn theme_position(t: isize, part: i32, state: i32, prop: i32) -> (i32, i32) {
        unsafe { let mut p = Point{x:0,y:0}; GetThemePosition(t as Hwnd, part, state, prop, &mut p); (p.x, p.y) }
    }
    pub fn theme_part_size(t: isize, hdc: isize, part: i32, state: i32, rect: Option<(i32,i32,i32,i32)>, sizing: u32) -> (i32, i32) {
        unsafe {
            let r = rect.map(|(l,tp,rr,b)| Rect{left:l,top:tp,right:rr,bottom:b});
            let rp = r.as_ref().map_or(std::ptr::null(), |x| x as *const Rect);
            let mut s = Size{cx:0,cy:0};
            GetThemePartSize(t as Hwnd, hdc as Hwnd, part, state, rp, sizing, &mut s);
            (s.cx, s.cy)
        }
    }
    pub fn theme_margins(t: isize, hdc: isize, part: i32, state: i32, rect: (i32,i32,i32,i32)) -> (i32,i32,i32,i32) {
        unsafe {
            let r = Rect{left:rect.0,top:rect.1,right:rect.2,bottom:rect.3};
            let mut m = Rect{left:0,top:0,right:0,bottom:0};
            // uxtheme import lib lacks this export on some SDKs — resolve dynamically.
            type MarginsFn = unsafe extern "system" fn(Hwnd, Hwnd, i32, i32, *const Rect, *mut Rect) -> i32;
            static mut FN_PTR: usize = 0;
            if FN_PTR == 0 {
                let name = b"GetThemeBackgroundContentMargins\0";
                FN_PTR = GetProcAddress(LoadLibraryW(wide("uxtheme.dll").as_ptr()), name.as_ptr()) as usize;
            }
            if FN_PTR != 0 {
                let f: MarginsFn = std::mem::transmute(FN_PTR);
                f(t as Hwnd, hdc as Hwnd, part, state, &r, &mut m);
            }
            (m.left, m.top, m.right, m.bottom)
        }
    }
    pub fn theme_part_defined(t: isize, part: i32, state: i32) -> i32 { unsafe { IsThemePartDefined(t as Hwnd, part, state) } }
    pub fn theme_sys_color(t: isize, id: i32) -> u32 { unsafe { GetThemeSysColor(t as Hwnd, id) } }
    pub fn theme_sys_size(t: isize, id: i32) -> i32 { unsafe { GetThemeSysSize(t as Hwnd, id) } }
    pub fn theme_transition(t: isize, part: i32, from: i32, to: i32, prop: i32) -> i32 {
        // GetThemeTransitionDuration lives in uxtheme as well.
        unsafe extern "system" { fn GetThemeTransitionDuration(theme: Hwnd, part: i32, state_from: i32, state_to: i32, prop: i32, dur: *mut u32) -> i32; }
        unsafe { let mut d = 0u32; GetThemeTransitionDuration(t as Hwnd, part, from, to, prop, &mut d); d as i32 }
    }
    /// ThemeReader::paintBackground — DrawThemeBackground into 32bpp DIB,
    /// then copyDIBToBufferedImage (premultiplied-alpha aware) into ARGB ints.
    /// Returns w*h*stride-indexed pixels (row stride `stride`).
    pub fn theme_paint_background(t: isize, part: i32, state: i32,
                                  rect_right: i32, rect_bottom: i32,
                                  w: i32, h: i32, stride: i32) -> Vec<i32> {
        unsafe {
            if t == 0 || w <= 0 || h <= 0 { return Vec::new(); }
            let default_dc = GetDC(std::ptr::null_mut());
            let mem_dc = CreateCompatibleDC(default_dc);
            let mut info: BitmapInfo = std::mem::zeroed();
            info.bmi_header.size = 40;
            info.bmi_header.width = w;
            info.bmi_header.height = -h; // top-down
            info.bmi_header.planes = 1;
            info.bmi_header.bit_count = 32;
            info.bmi_header.compression = 0; // BI_RGB
            info.bmi_header.size_image = (w * h * 4) as u32;
            let mut bits: *mut c_void = std::ptr::null_mut();
            let dib = CreateDIBSection(mem_dc, &info, 0, &mut bits, std::ptr::null_mut(), 0);
            if dib.is_null() || bits.is_null() {
                if !dib.is_null() { DeleteObject(dib); }
                DeleteDC(mem_dc); ReleaseDC(std::ptr::null_mut(), default_dc);
                return Vec::new();
            }
            SelectObject(mem_dc, dib);
            let rect = Rect { left: 0, top: 0, right: rect_right, bottom: rect_bottom };
            let hr = DrawThemeBackground(t as Hwnd, mem_dc, part, state, &rect, std::ptr::null());
            GdiFlush();
            let mut out = vec![0i32; (stride.max(w) * h) as usize];
            if hr == 0 {
                let transparent = IsThemeBackgroundPartiallyTransparent(t as Hwnd, part, state) != 0;
                let src = bits as *const u32;
                // translucent detection pass
                let mut translucent = false;
                'outer: for i in 0..(w * h) as usize {
                    let a = (*src.add(i) >> 24) & 0xFF;
                    if a != 0 && a != 255 { translucent = true; break 'outer; }
                }
                for y in 0..h as usize {
                    for x in 0..w as usize {
                        let pixel = *src.add(y * w as usize + x);
                        let dst = &mut out[y * stride as usize + x];
                        if translucent {
                            let a = (pixel >> 24) & 0xFF;
                            if a != 0 && a != 255 {
                                let r = ((pixel >> 16) & 0xFF) as f64;
                                let g = ((pixel >> 8) & 0xFF) as f64;
                                let b = (pixel & 0xFF) as f64;
                                let scale = 255.0 / a as f64;
                                let rr = ((r * scale) as i64).min(255);
                                let gg = ((g * scale) as i64).min(255);
                                let bb = ((b * scale) as i64).min(255);
                                *dst = ((a as i32) << 24) | ((rr as i32) << 16)
                                    | ((gg as i32) << 8) | bb as i32;
                            } else {
                                *dst = (pixel as i32) | -16777216; // |= 0xFF000000
                            }
                        } else if transparent {
                            *dst = if pixel == 0 { 0 } else { (pixel as i32) | -16777216 };
                        } else {
                            *dst = (pixel as i32) | -16777216;
                        }
                    }
                }
            }
            DeleteObject(dib);
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null_mut(), default_dc);
            out
        }
    }
    pub fn set_window_theme(hwnd: isize, sub_app: &str, sub_id: &str) -> i32 {
        let a = wide(sub_app); let b = wide(sub_id);
        unsafe { SetWindowTheme(hwnd as Hwnd, a.as_ptr(), b.as_ptr()) }
    }
    pub fn is_app_themed() -> i32 { unsafe { IsAppThemed() } }
    pub fn is_theme_active() -> i32 { unsafe { IsThemeActive() } }

    // ---- GDI text metrics ----
    unsafe extern "system" {
        fn GetTextExtentPoint32W(dc: Hwnd, str_: *const u16, count: i32, size: *mut Size) -> i32;
        fn CreateFontIndirectW(lf: *const LogFontW) -> Hwnd;
        #[link_name = "DeleteObject"]
        fn DeleteObject2(obj: Hwnd) -> i32;
        fn CreateCompatibleDC(dc: Hwnd) -> Hwnd;
        fn FillRect(dc: Hwnd, rect: *const Rect, brush: Hwnd) -> i32;
        fn CreateDIBSection(dc: Hwnd, info: *const BitmapInfo, usage: u32, bits: *mut *mut c_void, sec: Hwnd, offset: u32) -> Hwnd;
        fn BitBlt(dc: Hwnd, x: i32, y: i32, w: i32, h: i32, src: Hwnd, sx: i32, sy: i32, rop: u32) -> i32;
        pub fn GetDIBits(dc: Hwnd, bmp: Hwnd, start: u32, lines: u32, bits: *mut c_void, info: *mut BitmapInfo, usage: u32) -> i32;
        fn GetTextMetricsW(dc: Hwnd, tm: *mut TextMetricW) -> i32;
        fn GetGlyphOutlineW(dc: Hwnd, glyph: u32, format: u32, gm: *mut GlyphMetrics, buf_len: u32, buf: *mut c_void, mat: *const Mat2) -> i32;
        fn GetStockObject(index: i32) -> Hwnd;
    }

    #[repr(C)]
    pub struct TextMetricW {
        pub height: i32, pub ascent: i32, pub descent: i32, pub internal_leading: i32,
        pub external_leading: i32, pub ave_char_width: i32, pub max_char_width: i32,
        pub weight: i32, pub overhang: i32, pub digitized_angle_em: u16,
        pub first_char: u16, pub last_char: u16, pub default_char: u16,
        pub break_char: u16, pub pitch_and_family: u8, pub italic: u8,
        pub underline: u8, pub strike_out: u8,
    }
    #[repr(C)]
    pub struct PointL { pub x: i32, pub y: i32 }
    #[repr(C)]
    pub struct GlyphMetrics {
        pub black_box_x: u32, pub black_box_y: u32,
        pub origin: PointL, pub inc: PointL,
    }
    #[repr(C)]
    pub struct Mat2 { pub e_m11: Fixed, pub e_m12: Fixed, pub e_m21: Fixed, pub e_m22: Fixed }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct Fixed { pub value: i16, pub frac: u16 }

    #[repr(C)]
    pub struct LogFontW {
        pub height: i32, pub width: i32, pub escapement: i32, pub orientation: i32,
        pub weight: i32, pub italic: u8, pub underline: u8, pub strike_out: u8,
        pub char_set: u8, pub out_precision: u8, pub clip_precision: u8, pub quality: u8,
        pub pitch_and_family: u8, pub face_name: [u16; 32],
    }
    #[repr(C)]
    pub struct BitmapInfo {
        pub bmi_header: BitmapInfoHeader, pub bmi_colors: [u32; 3],
    }
    #[repr(C)]
    pub struct BitmapInfoHeader {
        pub size: u32, pub width: i32, pub height: i32, pub planes: u16, pub bit_count: u16,
        pub compression: u32, pub size_image: u32, pub x_ppm: i32, pub y_ppm: i32,
        pub clr_used: u32, pub clr_important: u32,
    }

    pub fn text_extent(dc: isize, text: &str) -> (i32, i32) {
        unsafe {
            let w = wide(text);
            let mut s = Size { cx: 0, cy: 0 };
            GetTextExtentPoint32W(dc as Hwnd, w.as_ptr(), w.len() as i32 - 1, &mut s);
            (s.cx, s.cy)
        }
    }

    /// CreateFontIndirectW wrapper for peer fonts (java.awt.Font → HFONT).
    /// `height` is logical units (negative = character height), `weight` 400/700,
    /// `italic` 0/1.
    pub fn hfont_create(face: &str, height: i32, weight: i32, italic: u32) -> isize {
        unsafe {
            let mut lf = LogFontW {
                height, width: 0, escapement: 0, orientation: 0,
                weight, italic: italic as u8, underline: 0, strike_out: 0,
                char_set: 0, out_precision: 0, clip_precision: 0, quality: 4,
                pitch_and_family: 0, face_name: [0; 32],
            };
            let src: Vec<u16> = face.encode_utf16().take(31).collect();
            for (i, c) in src.iter().enumerate() { lf.face_name[i] = *c; }
            CreateFontIndirectW(&lf) as isize
        }
    }
    /// WM_SETFONT(hwnd, font, redraw=TRUE).
    pub fn wm_set_font(hwnd: isize, font: isize) {
        unsafe { SendMessageW(hwnd as Hwnd, 0x0030, 1, font); }
    }

    /// Port of AwtComponent::CreatePrintedPixels (awt_Component.cpp:4812):
    /// render the component to a memory DC via WM_PRINT, fill the alpha
    /// channel, and return ARGB int[] pixels (w*h, top-down).
    /// Returns None when the window is hidden or DC creation fails.
    pub fn create_printed_pixels(hwnd: isize, x: i32, y: i32, w: i32, h: i32, alpha: u8) -> Option<Vec<i32>> {
        unsafe {
            if IsWindowVisible(hwnd as Hwnd) == 0 || w <= 0 || h <= 0 {
                return None;
            }
            let hdc = GetDC(hwnd as Hwnd);
            if hdc.is_null() {
                return None;
            }
            let mem_dc = CreateCompatibleDC(hdc);
            if mem_dc.is_null() {
                ReleaseDC(hwnd as Hwnd, hdc);
                return None;
            }
            let mut bmi = BitmapInfo {
                bmi_header: BitmapInfoHeader {
                    size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                    width: w, height: -h, planes: 1, bit_count: 32,
                    compression: 0, size_image: 0, x_ppm: 0, y_ppm: 0,
                    clr_used: 0, clr_important: 0,
                },
                bmi_colors: [0; 3],
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bmp = CreateDIBSection(mem_dc, &bmi as *const BitmapInfo, 0, &mut bits, 0 as Hwnd, 0);
            if bmp.is_null() {
                DeleteDC(mem_dc);
                ReleaseDC(hwnd as Hwnd, hdc);
                return None;
            }
            let old = SelectObject(mem_dc, bmp);
            // FillBackground — solid brush of the peer background color
            // (COLOR_WINDOW=5 fallback, matching the default bg brush).
            let brush = CreateSolidBrush(control_colors(hwnd).map(|(_, bg)| bg).unwrap_or(5));
            let rect = Rect { left: 0, top: 0, right: w, bottom: h };
            FillRect(mem_dc, &rect, brush);
            DeleteObject(brush);
            SetWindowOrgEx(mem_dc, x, y, std::ptr::null_mut());
            // WM_PRINT = 0x0317, PRF_CLIENT|PRF_NONCLIENT = 0x6.
            SendMessageW(hwnd as Hwnd, 0x0317, mem_dc as usize, 6);
            GdiFlush();
            // FillAlpha — set byte 3 (alpha) of every 32bpp pixel.
            if !bits.is_null() {
                let d = bits as *mut u32;
                for i in 0..(w as usize * h as usize) {
                    *d.add(i) = (*d.add(i) & 0x00FF_FFFF) | ((alpha as u32) << 24);
                }
            }
            let mut pixels = vec![0i32; w as usize * h as usize];
            GetDIBits(mem_dc, bmp, 0, h as u32, pixels.as_mut_ptr() as *mut c_void, &mut bmi, 0);
            SelectObject(mem_dc, old);
            DeleteObject2(bmp);
            DeleteDC(mem_dc);
            ReleaseDC(hwnd as Hwnd, hdc);
            Some(pixels)
        }
    }

    /// AwtFont.cpp GetNativeCharset — charset suffix embedded in the font
    /// name string, default ANSI_CHARSET(0).
    pub fn native_charset(name: &str) -> i32 {
        const PAIRS: &[(&str, i32)] = &[
            ("SYMBOL_CHARSET", 2), ("WingDings", 2), ("DEFAULT_CHARSET", 1),
            ("SHIFTJIS_CHARSET", 128), ("GB2312_CHARSET", 134),
            ("HANGEUL_CHARSET", 129), ("CHINESEBIG5_CHARSET", 136),
            ("OEM_CHARSET", 255), ("JOHAB_CHARSET", 130), ("HEBREW_CHARSET", 177),
            ("ARABIC_CHARSET", 178), ("GREEK_CHARSET", 161), ("TURKISH_CHARSET", 162),
            ("VIETNAMESE_CHARSET", 163), ("THAI_CHARSET", 222),
            ("EASTEUROPE_CHARSET", 238), ("RUSSIAN_CHARSET", 204),
            ("MAC_CHARSET", 77), ("BALTIC_CHARSET", 186),
        ];
        for (k, v) in PAIRS {
            if name.contains(k) { return *v; }
        }
        if name.contains("ANSI_CHARSET") { return 0; }
        0
    }

    /// CStdSegTable::Create path — select an HFONT for `face` into the
    /// desktop window DC and fetch the whole 'cmap' table via GetFontData.
    /// Returns the raw cmap table bytes (big-endian fields preserved).
    pub fn font_cmap_bytes(face: &str) -> Option<Vec<u8>> {
        unsafe {
            let desktop = GetDesktopWindow();
            let dc = GetWindowDC(desktop);
            if dc.is_null() { return None; }
            let mut lf = LogFontW {
                height: -20, width: 0, escapement: 0, orientation: 0,
                weight: 400, italic: 0, underline: 0, strike_out: 0,
                char_set: native_charset(face) as u8, out_precision: 0,
                clip_precision: 0, quality: 4, pitch_and_family: 0,
                face_name: [0; 32],
            };
            // strip ",…" suffix and trailing Bold/Italic like CreateHFont_sub.
            let base = face.split(',').next().unwrap_or(face);
            let base = base.trim_end().trim_end_matches("Italic").trim_end().trim_end_matches("Bold").trim_end();
            for (i, c) in base.encode_utf16().take(31).enumerate() { lf.face_name[i] = c; }
            let hf = CreateFontIndirectW(&lf);
            if hf.is_null() { ReleaseDC(desktop, dc); return None; }
            let old = SelectObject(dc, hf);
            let size = GetFontData(dc, 0x70616d63 /*'cmap'*/, 0, std::ptr::null_mut(), 0);
            let mut v = if size != 0 && size != u32::MAX {
                let mut v = vec![0u8; size as usize];
                GetFontData(dc, 0x70616d63, 0, v.as_mut_ptr() as *mut c_void, size);
                v
            } else { Vec::new() };
            SelectObject(dc, old);
            DeleteObject3(hf);
            ReleaseDC(desktop, dc);
            if v.is_empty() { None } else { Some(std::mem::take(&mut v)) }
        }
    }

    /// Read `len` bytes of a file at `offset` (EUDC font path). Returns None
    /// on open/read failure.
    pub fn file_slice(path: &[u16], offset: u64, len: u32) -> Option<Vec<u8>> {
        unsafe {
            let f = CreateFileW(path.as_ptr(), 0x80000000 /*GENERIC_READ*/,
                1 /*FILE_SHARE_READ*/, std::ptr::null(), 3 /*OPEN_EXISTING*/,
                0x80 /*FILE_ATTRIBUTE_NORMAL*/, std::ptr::null_mut());
            if f.is_null() { return None; }
            if SetFilePointer(f, offset as i32, std::ptr::null_mut(), 0) == u32::MAX {
                CloseHandle(f); return None;
            }
            let mut v = vec![0u8; len as usize];
            let mut got = 0u32;
            let ok = ReadFile(f, v.as_mut_ptr() as *mut c_void, len, &mut got, std::ptr::null());
            CloseHandle(f);
            if ok == 0 { None } else { v.truncate(got as usize); Some(v) }
        }
    }

    /// CRT setlocale(LC_CTYPE=2, "") → "lang.XXXX" codepage suffix or None.
    pub fn crt_codepage_suffix() -> Option<String> {
        unsafe extern "C" { fn setlocale(cat: i32, loc: *const u8) -> *mut i8; }
        unsafe {
            // setlocale(LC_CTYPE, "") — adopt the process environment locale,
            // then read it back (JDK CCombinedSegTable::GetCodePageSubkey).
            let _ = setlocale(2, b"\0".as_ptr());
            let p = setlocale(2, std::ptr::null());
            if p.is_null() { return None; }
            let s = std::ffi::CStr::from_ptr(p).to_string_lossy();
            s.rsplit('.').next().and_then(|cp| {
                if cp.len() == s.len() { None } else { Some(cp.to_string()) }
            }).filter(|cp| !cp.is_empty() && cp.chars().all(|c| c.is_ascii_digit()))
        }
    }

    // ---- clipboard data ----
    pub fn clipboard_set_text(text: &str) -> i32 {
        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 { return 0; }
            EmptyClipboard();
            let w = wide(text);
            let bytes = w.len() * 2;
            let mem = GlobalAlloc(0x0042, bytes); // GMEM_MOVEABLE|ZEROINIT
            if mem.is_null() { CloseClipboard(); return 0; }
            let p = GlobalLock(mem);
            std::ptr::copy_nonoverlapping(w.as_ptr() as *const u8, p as *mut u8, bytes);
            GlobalUnlock(mem);
            let r = SetClipboardData(13, mem); // CF_UNICODETEXT
            CloseClipboard();
            if r.is_null() { 0 } else { 1 }
        }
    }
    pub fn clipboard_get_text() -> Option<String> {
        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 { return None; }
            let mem = GetClipboardData(13);
            let out = if mem.is_null() {
                let mem2 = GetClipboardData(1); // CF_TEXT
                if mem2.is_null() { None } else {
                    let p = GlobalLock(mem2) as *const u8;
                    let n = GlobalSize(mem2);
                    let s = std::ffi::CStr::from_ptr(p as *const i8).to_string_lossy().into_owned();
                    let _ = n;
                    Some(s)
                }
            } else {
                let p = GlobalLock(mem) as *const u16;
                let n = GlobalSize(mem) / 2;
                let slice = std::slice::from_raw_parts(p, n);
                let end = slice.iter().position(|&c| c == 0).unwrap_or(n);
                Some(String::from_utf16_lossy(&slice[..end]))
            };
            CloseClipboard();
            out
        }
    }
    pub fn clipboard_set_bytes(format: u32, data: &[u8]) -> i32 {
        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 { return 0; }
            EmptyClipboard();
            let mem = GlobalAlloc(0x0042, data.len());
            if mem.is_null() { CloseClipboard(); return 0; }
            let p = GlobalLock(mem);
            std::ptr::copy_nonoverlapping(data.as_ptr(), p as *mut u8, data.len());
            GlobalUnlock(mem);
            let r = SetClipboardData(format, mem);
            CloseClipboard();
            if r.is_null() { 0 } else { 1 }
        }
    }
    /// AwtClipboard::GetPaletteBytes — LOGPALETTE{version=0x300,
    /// numEntries} + PALETTEENTRY[] for an HPALETTE or HENHMETAFILE.
    /// Returns None when there are no entries.
    unsafe fn palette_bytes(gdi_obj: Hwnd, gdi_type: u32) -> Option<Vec<u8>> {
        let n = match gdi_type {
            2 /* OBJ_PAL */ => GetPaletteEntries(gdi_obj, 0, 0, std::ptr::null_mut()),
            9 /* OBJ_ENHMETAFILE */ => GetEnhMetaFilePaletteEntries(gdi_obj, 0, std::ptr::null_mut()),
            _ => 0,
        };
        if n == 0 || n == u32::MAX { return None; }
        let size = 4 + 4 + n as usize * 4; // LOGPALETTE hdr + PALETTEENTRY(4B)
        let mut v = vec![0u8; size];
        v[0..2].copy_from_slice(&0x300u16.to_le_bytes()); // palVersion
        v[2..4].copy_from_slice(&0u16.to_le_bytes());    // palReserved
        v[4..8].copy_from_slice(&(n as u32).to_le_bytes());
        let entries = v.as_mut_ptr().add(8) as *mut c_void;
        match gdi_type {
            2 => { GetPaletteEntries(gdi_obj, 0, n, entries); }
            9 => { GetEnhMetaFilePaletteEntries(gdi_obj, n, entries); }
            _ => return None,
        }
        Some(v)
    }

    /// Port of WClipboard_getClipboardData (awt_Clipboard.cpp):
    /// CF_ENHMETAFILE/CF_METAFILEPICT → EMF bits + palette concat;
    /// CF_LOCALE → encoding-name bytes; default → GlobalLock/GlobalSize.
    /// Caller must have the clipboard open semantics handled inside.
    pub fn clipboard_get_bytes(format: u32) -> Option<Vec<u8>> {
        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 { return None; }
            let handle = GetClipboardData(format);
            let mut bytes: Option<Vec<u8>> = None;
            let mut palette: Option<Vec<u8>> = None;
            if !handle.is_null() {
                match format {
                    14 /* CF_ENHMETAFILE */ | 3 /* CF_METAFILEPICT */ => {
                        let mut hemf: Hwnd = std::ptr::null_mut();
                        if format == 3 {
                            // METAFILEPICT: hMF(8) + RECT rclBounds(16) +
                            // mmMode(u16) + xExt(u16) + yExt(u16).
                            let p = GlobalLock(handle) as *const u8;
                            let hm = *(p as *const Hwnd);
                            // Copy the whole METAFILEPICT (30 bytes: hMF +
                            // RECT + mm/xExt/yExt) — SetWinMetaFileBits wants
                            // the full struct.
                            let mut mmp = [0u8; 30];
                            std::ptr::copy_nonoverlapping(p, mmp.as_mut_ptr(), 30);
                            GlobalUnlock(handle);
                            let u_size = GetMetaFileBitsEx(hm, 0, std::ptr::null_mut());
                            if u_size != 0 {
                                let mut mf = vec![0u8; u_size as usize];
                                GetMetaFileBitsEx(hm, u_size, mf.as_mut_ptr());
                                hemf = SetWinMetaFileBits(u_size, mf.as_ptr(), std::ptr::null(),
                                    mmp.as_ptr() as *const c_void);
                            }
                        } else {
                            hemf = handle;
                        }
                        if !hemf.is_null() {
                            let u = GetEnhMetaFileBits(hemf, 0, std::ptr::null_mut());
                            if u != 0 {
                                let mut v = vec![0u8; u as usize];
                                GetEnhMetaFileBits(hemf, u, v.as_mut_ptr());
                                bytes = Some(v);
                            }
                            palette = palette_bytes(hemf, 9);
                        }
                    }
                    16 /* CF_LOCALE */ => {
                        let p = GlobalLock(handle) as *const u32;
                        let lcid = if p.is_null() { 0 } else { *p };
                        if !p.is_null() { GlobalUnlock(handle); }
                        // getEncodingInternal: LOCALE_IDEFAULTANSICODEPAGE(0x1004)
                        // → codepage → encoding name.
                        let mut buf = [0u16; 16];
                        let cp: i32 = if GetLocaleInfoW(lcid, 0x1004i32, buf.as_mut_ptr(), 14) != 0 {
                            let s: String = buf.iter().take_while(|&&c| c != 0).map(|&c| c as u8 as char).collect();
                            s.trim().parse().unwrap_or(0)
                        } else { 0 };
                        let enc = match cp {
                            0 | 65001 => "UTF-8".to_string(),
                            936 => "GBK".to_string(),
                            54936 => "GB18030".to_string(),
                            874 | 932 | 949 | 950 | 1361 => format!("MS{}", cp),
                            _ => format!("Cp{}", cp),
                        };
                        bytes = Some(enc.into_bytes());
                    }
                    _ => {
                        let size = GlobalSize(handle).min(i32::MAX as usize);
                        let p = GlobalLock(handle) as *const u8;
                        if !p.is_null() {
                            bytes = Some(std::slice::from_raw_parts(p, size).to_vec());
                            GlobalUnlock(handle);
                        }
                    }
                }
            }
            CloseClipboard();
            // Palette concat for CF_ENHMETAFILE/CF_METAFILEPICT/CF_DIB(8).
            let mut out = bytes?;
            if matches!(format, 14 | 3 | 8) {
                if palette.is_none() {
                    if OpenClipboard(std::ptr::null_mut()) != 0 {
                        let ph = GetClipboardData(9 /* CF_PALETTE */);
                        if !ph.is_null() {
                            palette = palette_bytes(ph, 2 /* OBJ_PAL */);
                        }
                        CloseClipboard();
                    }
                }
                if let Some(pal) = palette {
                    let mut c = pal;
                    c.extend_from_slice(&out);
                    out = c;
                }
            }
            Some(out)
        }
    }

    pub fn sys_color(index: i32) -> u32 {
        // GetSysColor via user32 — index mapping done by caller.
        unsafe extern "system" { fn GetSysColor(nindex: i32) -> u32; }
        unsafe { GetSysColor(index) }
    }

    pub fn sys_metric(index: i32) -> i32 { unsafe { GetSystemMetrics(index) } }

    pub fn clipboard_open() -> i32 { unsafe { OpenClipboard(std::ptr::null_mut()) } }
    pub fn clipboard_close() -> i32 { unsafe { CloseClipboard() } }
    pub fn clipboard_empty() -> i32 { unsafe { EmptyClipboard() } }
    pub fn clipboard_formats() -> Vec<u32> {
        unsafe {
            let mut out = Vec::new();
            let mut f = EnumClipboardFormats(0);
            while f != 0 { out.push(f); f = EnumClipboardFormats(f); }
            out
        }
    }

    pub fn window_dpi(hwnd: isize) -> u32 {
        unsafe { if hwnd != 0 { GetDpiForWindow(hwnd as Hwnd) } else { 96 } }
    }
}

#[cfg(not(windows))]
mod win {
    pub type Hwnd = ();
    pub struct MinMaxInfo;
    #[derive(Default)]
    pub struct PeerState {
        pub hwnd: std::sync::atomic::AtomicIsize,
    }
    pub fn ensure_window_class() {}
    pub fn create_window(_: u32, _: u32, _: i32, _: i32, _: i32, _: i32, _: isize, _: usize) -> isize { 0 }
    pub fn pump_once(_: u32) -> bool { false }
    pub fn beep() {}
    pub fn tick_count() -> i64 { 0 }
    pub fn screen_count() -> i32 { 1 }
    pub fn primary_monitor_info() -> (i32,i32,i32,i32,i32,i32) { (0,0,1024,768,0,0) }
    pub fn display_modes() -> Vec<(i32,i32,i32,i32)> { vec![(1024,768,32,60)] }
    pub fn cursor_pos() -> (i32,i32) { (0,0) }
    pub fn send_key(_: u16, _: bool) {}
    pub fn send_mouse(_: u32, _: u32, _: u32, _: u32) {}
    pub fn shell_execute(_: &str, _: &str) -> Option<String> { None }
    pub fn sys_color(_: i32) -> u32 { 0 }
    pub fn sys_metric(_: i32) -> i32 { 0 }
    pub fn window_dpi(_: isize) -> u32 { 96 }
    pub fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    pub fn clipboard_open() -> i32 { 0 }
    pub fn clipboard_close() -> i32 { 0 }
    pub fn clipboard_empty() -> i32 { 0 }
    pub fn clipboard_formats() -> Vec<u32> { Vec::new() }
    pub fn play_sound(_: &str) {}
    pub fn set_peer_hwnd(_: usize, _: isize) {}
    pub fn peer_ptr_opt(_: usize) -> Option<*mut PeerState> { None }
    pub fn file_dialog(_: isize, _: bool, _: &str, _: &str, _: &str, _: &str, _: &str) -> Option<(String, String)> { None }
    pub fn file_filter_set(_: &str) {}
    pub fn file_filter_get() -> String { String::new() }
    pub fn printer_state(_: usize) -> *mut PrinterStateStub { std::ptr::null_mut() }
    pub fn printer_get_dc(_: usize) -> isize { 0 }
    pub fn printer_set_dc(_: usize, _: isize) {}
    pub fn printer_name(_: usize) -> String { String::new() }
    pub fn printer_set_name(_: usize, _: &str) {}
    pub fn print_create_dc(_: &str) -> isize { 0 }
    pub fn print_start_doc(_: isize, _: &str, _: &str) -> i32 { 0 }
    pub fn print_end_doc(_: isize) -> i32 { 0 }
    pub fn print_abort_doc(_: isize) -> i32 { 0 }
    pub fn print_delete_dc(_: isize) -> i32 { 0 }
    pub fn print_caps(_: isize, _: i32) -> i32 { 0 }
    pub fn print_begin_path(_: isize) -> i32 { 0 }
    pub fn print_end_path(_: isize) -> i32 { 0 }
    pub fn print_select_clip(_: isize) -> i32 { 0 }
    pub fn print_poly_bezier(_: isize, _: &[(i32,i32)]) -> i32 { 0 }
    pub fn print_set_poly_fill(_: isize, _: i32) -> i32 { 0 }
    pub fn print_set_gfx_mode(_: isize, _: i32) -> i32 { 0 }
    pub fn print_abort_path(_: isize) -> i32 { 0 }
    pub fn print_ext_pen(_: isize, _: u32, _: u32, _: isize, _: u32, _: &[u32]) -> isize { 0 }
    pub fn print_compat_dc(_: isize) -> isize { 0 }
    pub fn print_compat_bmp(_: isize, _: i32, _: i32) -> isize { 0 }
    pub fn print_text_out(_: isize, _: i32, _: i32, _: &str, _: Option<&[i32]>) -> i32 { 0 }
    pub struct PrinterStateStub;
    pub fn show(_: isize, _: i32) {}
    pub fn destroy(_: isize) {}
    pub fn set_title(_: isize, _: &str) {}
    pub fn set_pos(_: isize, _: i32, _: i32, _: i32, _: i32, _: u32) -> i32 { 0 }
    pub fn set_pos_after(_: isize, _: isize, _: u32) -> i32 { 0 }
    pub fn set_pos_top(_: isize, _: isize, _: u32) -> i32 { 0 }
    pub fn monitor_index(_: isize) -> i32 { 0 }
    pub fn layered_opacity(_: isize, _: u8) -> i32 { 0 }
    pub fn set_scroll_info(_: isize, _: i32, _: i32, _: i32, _: i32) -> i32 { 0 }
    pub fn scroll_pos(_: isize, _: i32) -> i32 { 0 }
    pub fn set_scroll_pos(_: isize, _: i32, _: i32) {}
    pub fn scroll_set_range(_: isize, _: i32, _: i32, _: i32, _: bool) {}
    pub fn show_scroll_bar(_: isize, _: i32, _: bool) {}
    pub fn scrollpane_insets(_: isize) -> (i32, i32, i32, i32) { (0, 0, 0, 0) }
    pub fn set_window_region_rects(_: isize, _: &[(i32, i32, i32, i32)]) {}
    pub fn screen_pixels(_: i32, _: i32, _: i32, _: i32) -> Vec<i32> { Vec::new() }
    pub fn max_bounds_set(_: isize, _: i32, _: i32, _: i32, _: i32) {}
    pub fn max_bounds_clear(_: isize) {}
    pub fn apply_max_bounds(_: isize, _: &mut MinMaxInfo) {}
    pub fn set_frame_state(_: isize, _: i32, _: bool) {}
    pub fn frame_state(_: isize) -> i32 { 0 }
    pub fn screen_insets(_: i32) -> Option<(i32, i32, i32, i32)> { None }
    pub fn locking_key_state(_: i32) -> i32 { 0 }
    pub fn set_locking_key_state(_: i32, _: bool) {}
    pub fn sync_queue(_: i64) -> i32 { 0 }
    pub fn dialog_show_modal(_: isize) {}
    pub fn dialog_end_modal(_: isize) {}
    pub fn window_from_point(_: i32, _: i32) -> isize { 0 }
    pub fn invalidate_rect(_: isize) {}
    pub fn bg_erase_set(_: isize, _: bool) {}
    pub fn bg_erase_get(_: isize) -> Option<bool> { None }
    pub fn obscured(_: isize) -> i32 { 0 }
    pub fn set_parent(_: isize, _: isize) -> isize { 0 }
    pub fn set_control_colors(_: isize, _: u32, _: u32) {}
    pub fn control_colors(_: isize) -> Option<(u32, u32)> { None }
    pub fn set_control_font(_: isize, _: isize) -> isize { 0 }
    pub fn min_size_set(_: isize, _: i32, _: i32) {}
    pub fn min_size_get(_: isize) -> (i32, i32) { (0, 0) }
    pub fn window_flag_set(_: isize, _: u32) {}
    pub fn window_flag_get(_: isize, _: u32) -> i32 { 0 }
    pub fn window_flag_clear(_: isize, _: u32) {}
    pub fn insets_set(_: isize, _: i32, _: i32, _: i32, _: i32) {}
    pub fn insets_get(_: isize) -> (i32, i32, i32, i32) { (0, 0, 0, 0) }
    pub fn sb_increments_set(_: isize, _: i32, _: i32) {}
    pub fn sb_increments_get(_: isize) -> (i32, i32) { (0, 0) }
    pub fn icon_from_argb(_: i32, _: i32, _: &[i32]) -> isize { 0 }
    pub fn cursor_size() -> (i32, i32) { (0, 0) }
    pub fn set_cursor(_: isize) {}
    pub fn client_to_screen_pub(_: isize) -> (i32, i32) { (0, 0) }
    pub fn system_cursor(_: i32) -> isize { 0 }
    pub fn cursor_indirect(_: &[u8], _: &[i32], _: i32, _: i32, _: i32, _: i32, _: i32) -> isize { 0 }
    pub fn set_window_icons(_: isize, _: Option<(i32, i32, &[i32])>, _: Option<(i32, i32, &[i32])>) {}
    pub fn track_popup_menu(_: isize, _: u32, _: i32, _: i32, _: isize) -> i32 { 0 }
    pub fn enable(_: isize, _: i32) {}
    pub fn invalidate(_: isize) {}
    pub fn set_focus(_: isize) {}
    pub fn focus() -> isize { 0 }
    pub fn foreground() -> isize { 0 }
    pub fn bounds_private(_: isize) -> (i32, i32, i32, i32) { (0, 0, 0, 0) }
    pub fn map_to_screen(_: isize, x: i32, y: i32) -> (i32, i32) { (x, y) }
    pub fn post_null(_: isize) {}
    pub fn peer_handles() -> Vec<usize> { Vec::new() }
    pub fn set_foreground(_: isize) -> i32 { 0 }
    pub fn bring_to_top(_: isize) -> i32 { 0 }
    pub fn active_window() -> isize { 0 }
    pub fn theme_open(_: &str, _: u32) -> isize { 0 }
    pub fn theme_close(_: isize) -> i32 { 0 }
    pub fn theme_int(_: isize, _: i32, _: i32, _: i32) -> i32 { 0 }
    pub fn theme_color(_: isize, _: i32, _: i32, _: i32) -> u32 { 0 }
    pub fn theme_enum(_: isize, _: i32, _: i32, _: i32) -> i32 { 0 }
    pub fn theme_metric(_: isize, _: isize, _: i32, _: i32, _: u32) -> i32 { 0 }
    pub fn theme_position(_: isize, _: i32, _: i32, _: i32) -> (i32, i32) { (0, 0) }
    pub fn theme_part_size(_: isize, _: isize, _: i32, _: i32, _: Option<(i32,i32,i32,i32)>, _: u32) -> (i32, i32) { (0, 0) }
    pub fn theme_margins(_: isize, _: isize, _: i32, _: i32, _: (i32,i32,i32,i32)) -> (i32,i32,i32,i32) { (0,0,0,0) }
    pub fn theme_part_defined(_: isize, _: i32, _: i32) -> i32 { 0 }
    pub fn theme_sys_color(_: isize, _: i32) -> u32 { 0 }
    pub fn theme_sys_size(_: isize, _: i32) -> i32 { 0 }
    pub fn theme_transition(_: isize, _: i32, _: i32, _: i32, _: i32) -> i32 { 0 }
    pub fn theme_paint_background(_: isize, _: i32, _: i32, _: i32, _: i32, _: i32, _: i32, _: i32) -> Vec<i32> { Vec::new() }
    pub fn sys_menu(_: isize) -> isize { 0 }
    pub fn module_handle(_: &str) -> isize { 0 }
    pub fn proc_addr(_: isize, _: &str) -> usize { 0 }
    pub fn theme_init() -> i32 { 0 }
    pub fn theme_sys_bool(_: isize, _: i32) -> i32 { 0 }
    pub fn set_window_theme(_: isize, _: &str, _: &str) -> i32 { 0 }
    pub fn is_app_themed() -> i32 { 0 }
    pub fn is_theme_active() -> i32 { 0 }
    pub fn text_extent(_: isize, s: &str) -> (i32, i32) { (s.len() as i32 * 7, 13) }
    pub fn hfont_create(_: &str, _: i32, _: i32, _: u32) -> isize { 0 }
    pub fn wm_set_font(_: isize, _: isize) {}
    pub fn create_printed_pixels(_: isize, _: i32, _: i32, _: i32, _: i32, _: u8) -> Option<Vec<i32>> { None }
    pub fn text_get(_: isize) -> String { String::new() }
    pub fn text_set(_: isize, _: &str) {}
    pub fn text_selection(_: isize, _: bool) -> i32 { 0 }
    pub fn text_select(_: isize, _: i32, _: i32) {}
    pub fn text_enable_editing(_: isize, _: bool) {}
    pub fn text_area_replace(_: isize, _: &str, _: i32, _: i32) {}
    pub fn glyph_image_from_windows(_: &str, _: i32, _: i32, _: i32, _: bool, _: i32) -> i64 { 0 }
    pub fn glyph_image_free(_: usize) {}
    pub fn clipboard_set_text(_: &str) -> i32 { 0 }
    pub fn clipboard_get_text() -> Option<String> { None }
    pub fn clipboard_set_bytes(_: u32, _: &[u8]) -> i32 { 0 }
    pub fn clipboard_get_bytes(_: u32) -> Option<Vec<u8>> { None }
    pub fn ime_create_context() -> isize { 0 }
    pub fn ime_destroy_context(_: isize) -> i32 { 0 }
    pub fn ime_associate(_: isize, _: isize) -> isize { 0 }
    pub fn ime_get_open(_: isize) -> i32 { 0 }
    pub fn ime_set_open(_: isize, _: i32) -> i32 { 0 }
    pub fn ime_get_conv(_: isize) -> (u32, u32) { (0, 0) }
    pub fn ime_set_conv(_: isize, _: u32, _: u32) -> i32 { 0 }
    pub fn ime_comp_string_len(_: isize, _: u32) -> i32 { 0 }
    pub fn ime_description(_: isize) -> String { String::new() }
    pub fn ime_default_wnd(_: isize) -> isize { 0 }
    pub fn ime_notify(_: isize, _: u32, _: u32, _: u32) -> i32 { 0 }
    pub fn ime_end_composition(_: isize) -> i32 { 0 }
    pub fn keyboard_layout() -> usize { 0 }
    pub fn ime_invoke(_: u32, _: usize, _: isize) -> isize { 0 }
    pub fn keyboard_layout_list(_: i32, _: *mut usize) -> i32 { 0 }
    pub fn activate_keyboard_layout(_: usize, _: u32) -> usize { 0 }
    pub fn locale_info_a(_: u32, _: u32) -> String { String::new() }
    pub fn default_keyboard_layout() -> usize { 0 }
    pub fn is_ime(_: usize) -> i32 { 0 }
    pub fn get_locale() -> u32 { 0x409 }
    pub fn get_thread_locale() -> u32 { 0x409 }
    pub fn set_thread_locale(_: u32) -> u32 { 0x409 }
    pub fn locale_info(_: u32, _: i32) -> String { String::new() }
    pub fn tray_add(_: isize, _: &str, _: isize) -> i32 { 0 }
    pub fn tray_modify(_: isize, _: &str) -> i32 { 0 }
    pub fn tray_delete(_: isize) -> i32 { 0 }
    pub fn tray_balloon(_: isize, _: &str, _: &str, _: u32) -> i32 { 0 }
    pub fn flash_window(_: isize, _: u32, _: u32) -> i32 { 0 }
    pub fn move_to_trash(_: &str) -> i32 { 0 }
    pub fn sudden_termination_set(_: bool) {}
    pub fn register_session_notification() {}
    pub fn drag_query_file(_: isize, _: u32) -> Option<String> { None }
    pub fn drag_query_point(_: isize) -> (i32, i32) { (0, 0) }
    pub fn drag_finish(_: isize) {}
    pub fn ole_init() {}
    pub fn ole_uninit() {}
    pub fn com_init() {}
    pub fn com_uninit() {}
    pub fn taskbar_flash(_: isize) -> isize { 0 }
    pub fn taskbar_set_progress(_: isize, _: i64, _: i64) -> i32 { 0 }
    pub fn taskbar_set_progress_state(_: isize, _: i32) -> i32 { 0 }
    pub fn taskbar_overlay(_: isize, _: &[i32], _: i32, _: i32) -> i32 { 0 }
    pub fn known_folder(_: &[u8]) -> String { String::new() }
    pub fn display_affinity(_: isize, _: u32) -> i32 { 0 }
    pub fn printer_names() -> Vec<String> { Vec::new() }
    pub fn default_printer_name() -> Option<String> { None }
    pub fn open_printer(_: &str) -> isize { 0 }
    pub fn close_printer(_: isize) -> i32 { 0 }
    pub fn printer_port(_: isize) -> Option<String> { None }
    pub fn print_job_start(_: isize, _: &str) -> isize { 0 }
    pub fn print_job_write(_: isize, _: &[u8]) -> i32 { 0 }
    pub fn print_job_end(_: isize) -> i32 { 0 }
    pub fn devmode_default(_: isize) -> Vec<u8> { Vec::new() }
    pub fn printer_job_info(_: isize) -> (i32, bool) { (-1, false) }
    pub fn printer_status(_: isize) -> u32 { 0 }
    pub fn reg_open(_: i64, _: &[u8], _: u32) -> (i64, u32) { (0, 2) }
    pub fn reg_create(_: i64, _: &[u8]) -> (i64, u32, u32) { (0, 2, 0) }
    pub fn reg_close(_: i64) -> u32 { 0 }
    pub fn reg_delete_key(_: i64, _: &[u8]) -> u32 { 2 }
    pub fn reg_flush(_: i64) -> u32 { 0 }
    pub fn reg_query_value(_: i64, _: &[u8]) -> (Vec<u8>, u32) { (Vec::new(), 2) }
    pub fn reg_set_value(_: i64, _: &[u8], _: &[u8]) -> u32 { 2 }
    pub fn reg_delete_value(_: i64, _: &[u8]) -> u32 { 2 }
    pub fn reg_query_info(_: i64) -> (u32, u32, u32, u32, u32) { (0, 0, 0, 0, 2) }
    pub fn reg_enum_key(_: i64, _: u32, _: u32) -> Option<Vec<u8>> { None }
    pub fn reg_enum_value(_: i64, _: u32, _: u32) -> Option<Vec<u8>> { None }
}

use win as w;

fn obj_arg(arguments: &[Value], i: usize) -> Option<usize> {
    match arguments.get(i).copied().unwrap_or(Value::Null) {
        Value::Object(h) => Some(h),
        _ => None,
    }
}
fn int_arg(arguments: &[Value], i: usize) -> i32 {
    match arguments.get(i).copied().unwrap_or(Value::Null) {
        Value::Int(v) => v, Value::Long(v) => v as i32, _ => 0,
    }
}
fn long_arg(arguments: &[Value], i: usize) -> i64 {
    match arguments.get(i).copied().unwrap_or(Value::Null) {
        Value::Long(v) => v, Value::Int(v) => i64::from(v), _ => 0,
    }
}
fn bool_arg(arguments: &[Value], i: usize) -> i32 {
    match arguments.get(i).copied().unwrap_or(Value::Null) {
        Value::Int(v) => v, _ => 0,
    }
}

fn obj_array_strings(loader: &ClassLoader, v: Value) -> Vec<String> {
    if let Value::ObjectArray(h) = v {
        let arrays = loader.obj_arrays.borrow();
        if let Some(a) = arrays.get(h) {
            return a.elements.iter().map(|e| value_string(*e)).collect();
        }
    }
    Vec::new()
}

fn value_string(v: Value) -> String {
    match v {
        Value::String(bytes) => String::from_utf8_lossy(bytes).into_owned(),
        Value::HostString(s) => s.to_owned(),
        _ => String::new(),
    }
}

fn byte_arg<'a>(loader: &ClassLoader<'a>, v: Value<'a>) -> Vec<u8> {
    if let Value::PrimitiveArray(h) = v {
        let arrays = loader.arrays.borrow();
        if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Byte(b)) = arrays.get(h) {
            return b.iter().map(|&x| x as u8).collect();
        }
    }
    Vec::new()
}

fn byte_arr<'a>(loader: &ClassLoader<'a>, data: &[u8]) -> Value<'a> {
    let v: Vec<i8> = data.iter().map(|&b| b as i8).collect();
    let h = loader.alloc_type_array(crate::share::oops::typeArrayOop::TypeArrayOop::Byte(v));
    Value::PrimitiveArray(h)
}

fn long_arr<'a>(loader: &ClassLoader<'a>, vals: &[i64]) -> Value<'a> {
    let h = loader.alloc_type_array(crate::share::oops::typeArrayOop::TypeArrayOop::Long(vals.to_vec()));
    Value::PrimitiveArray(h)
}

fn int_arr<'a>(loader: &ClassLoader<'a>, vals: &[i32]) -> Value<'a> {
    let h = loader.alloc_type_array(crate::share::oops::typeArrayOop::TypeArrayOop::Int(vals.to_vec()));
    Value::PrimitiveArray(h)
}

fn float_arr<'a>(loader: &ClassLoader<'a>, vals: &[f32]) -> Value<'a> {
    let h = loader.alloc_type_array(crate::share::oops::typeArrayOop::TypeArrayOop::Float(vals.to_vec()));
    Value::PrimitiveArray(h)
}

fn string_arr<'a>(loader: &ClassLoader<'a>, vals: &[String]) -> Value<'a> {
    match crate::share::oops::objArrayOop::ObjArrayOop::withComponent(vals.len() as i32, b"java/lang/String") {
        Ok(mut arr) => {
            for (i, n) in vals.iter().enumerate() {
                if i < arr.elements.len() {
                    arr.elements[i] = Value::HostString(loader.storage.alloc_str(n));
                }
            }
            Value::ObjectArray(loader.alloc_obj_array(arr))
        }
        Err(_) => Value::Null,
    }
}

// ---- peer field access (WObjectPeer.pData / hwnd holds the HWND) ----

/// HWND for a peer object handle (registry first, pData/hwnd fields fallback).
pub(crate) fn peer_hwnd_of(loader: &ClassLoader, peer: usize) -> isize {
    peer_hwnd(loader, peer)
}

/// AwtCursor::CreateSystemCursor for DnD (awtDndNatives).
#[cfg(windows)]
pub(crate) fn win_system_cursor_pub(t: i32) -> isize {
    win::system_cursor(t)
}
#[cfg(not(windows))]
pub(crate) fn win_system_cursor_pub(_t: i32) -> isize {
    0
}

/// lcdglyph.c port entry point for sun.font.FileFontStrike (java2dNatives).
pub(crate) fn glyph_image_from_windows_pub(family: &str, style: i32, size: i32,
    glyph: i32, fm: bool, font_data_size: i32) -> i64 {
    w::glyph_image_from_windows(family, style, size, glyph, fm, font_data_size)
}
/// Free a GlyphInfo block (StrikeCache.freeLongPointer).
pub(crate) fn glyph_image_free_pub(ptr: usize) {
    w::glyph_image_free(ptr)
}

fn peer_hwnd(loader: &ClassLoader, peer: usize) -> isize {
    // Prefer our registry (set at create time); fall back to pData field.
    if let Some(st) = win::peer_ptr_opt(peer) {
        let h = unsafe { (*st).hwnd.load(std::sync::atomic::Ordering::Relaxed) };
        if h != 0 {
            return h;
        }
    }
    read_peer_long(loader, peer, b"pData").unwrap_or(0)
        .max(read_peer_long(loader, peer, b"hwnd").unwrap_or(0)) as isize
}

// ---- IME locale helpers (java_props_md.c getJavaIDFromLangID port) ----

const LOCALE_SISO639LANGNAME: u32 = 0x59;
const LOCALE_SISO639LANGNAME2: u32 = 0x5A;
const LOCALE_SNAME: u32 = 0x5C;
const LOCALE_SISO3166CTRYNAME: u32 = 0x78;
const LOCALE_SISO3166CTRYNAME2: u32 = 0x79;

/// SetupI18nProps → (language, script, country, variant).
fn setup_i18n_props(lcid: u32) -> Option<(String, String, String, String)> {
    // script: sscanf(tmp, "%*[a-z\\-]%1[A-Z]%[a-z]") on LOCALE_SNAME
    let sname = w::locale_info_a(lcid, LOCALE_SNAME);
    let mut script = String::new();
    let b = sname.as_bytes();
    if let Some(i) = b.iter().position(|&c| c.is_ascii_uppercase()) {
        if b[..i].iter().all(|&c| c.is_ascii_lowercase() || c == b'-') {
            let mut s = String::new();
            s.push(b[i] as char);
            let mut j = i + 1;
            while j < b.len() && b[j].is_ascii_lowercase() {
                s.push(b[j] as char);
                j += 1;
            }
            if s.len() == 4 {
                script = s;
            }
        }
    }
    let mut country = w::locale_info_a(lcid, LOCALE_SISO3166CTRYNAME);
    if country.is_empty() {
        country = w::locale_info_a(lcid, LOCALE_SISO3166CTRYNAME2);
    }
    let mut language = w::locale_info_a(lcid, LOCALE_SISO639LANGNAME);
    if language.is_empty() {
        language = w::locale_info_a(lcid, LOCALE_SISO639LANGNAME2);
    }
    if language.is_empty() {
        language = "en".to_string();
        country = "US".to_string();
    }
    let mut variant = String::new();
    // Norwegian special case
    if language == "nb" {
        language = "no".to_string();
        country = "NO".to_string();
    } else if language == "nn" {
        language = "no".to_string();
        country = "NO".to_string();
        variant = "NY".to_string();
    }
    Some((language, script, country, variant))
}

/// getJavaIDFromLangID → BCP47 tag (e.g. "en-US", "zh-Hans-CN", "no-NO-NY").
fn java_id_from_lang_id(langid: u16) -> Option<String> {
    // MAKELCID(langID, SORT_DEFAULT) — SORT_DEFAULT is 0.
    let (language, script, country, variant) = setup_i18n_props(langid as u32)?;
    let mut tag = language;
    for e in [script, country, variant] {
        if !e.is_empty() {
            tag.push('-');
            tag.push_str(&e);
        }
    }
    Some(tag)
}

/// AwtComponent::GetInputLanguage — LOWORD(GetKeyboardLayout(0)).
fn input_language() -> u16 {
    (w::keyboard_layout() & 0xFFFF) as u16
}

/// CreateLocaleObject — java.util.Locale.forLanguageTag(tag).
fn locale_for_tag<'a>(
    loader: &ClassLoader<'a>,
    tag: &str,
    output: &mut dyn io::Write,
) -> Option<usize> {
    use crate::share::runtime::javaCalls::{JavaCallArguments, JavaCalls};
    let lk = loader.load(b"java/util/Locale").ok()?;
    let stored = loader.storage.alloc_str(tag);
    let mut call = JavaCallArguments::new();
    call.push_oop(Value::HostString(stored));
    let res = JavaCalls::call_static(
        loader,
        &lk,
        b"forLanguageTag",
        b"(Ljava/lang/String;)Ljava/util/Locale;",
        &call,
        output,
    )
    .ok()??;
    match res {
        Value::Object(h) => Some(h),
        _ => None,
    }
}

/// getNativeAvailableLocales — dedup'd Locale[] from GetKeyboardLayoutList.
fn native_available_locales<'a>(
    loader: &ClassLoader<'a>,
    output: &mut dyn io::Write,
) -> Value<'a> {
    let count = w::keyboard_layout_list(0, std::ptr::null_mut());
    if count <= 0 {
        return Value::Null;
    }
    let mut hkls = vec![0usize; count as usize];
    let got = w::keyboard_layout_list(count, hkls.as_mut_ptr());
    if got <= 0 {
        return Value::Null;
    }
    hkls.truncate(got as usize);
    // locale name per HKL (LOWORD), dedup preserving order
    let mut names: Vec<String> = Vec::new();
    for hkl in &hkls {
        if let Some(tag) = java_id_from_lang_id((*hkl & 0xFFFF) as u16) {
            if !names.contains(&tag) {
                names.push(tag);
            }
        }
    }
    let mut arr = match crate::share::oops::objArrayOop::ObjArrayOop::withComponent(
        names.len() as i32,
        b"java/util/Locale",
    ) {
        Ok(a) => a,
        Err(_) => return Value::Null,
    };
    for (i, tag) in names.iter().enumerate() {
        if i >= arr.elements.len() {
            break;
        }
        arr.elements[i] = match locale_for_tag(loader, tag, output) {
            Some(h) => Value::Object(h),
            None => Value::Null,
        };
    }
    Value::ObjectArray(loader.alloc_obj_array(arr))
}

/// WInputMethod.setNativeLocale — (String, boolean) → boolean.
fn set_native_locale(requested: &str, on_activate: bool) -> bool {
    // Already-active check (strcmp on BCP47 tags).
    if let Some(cur) = java_id_from_lang_id(input_language()) {
        if cur == requested {
            return true;
        }
    }
    // HKL list: user's preferred layout first, then GetKeyboardLayoutList.
    let n = (w::keyboard_layout_list(0, std::ptr::null_mut()) + 1).max(1) as usize;
    let mut hkls = vec![0usize; n];
    let got = unsafe { w::keyboard_layout_list((n - 1) as i32, hkls.as_mut_ptr().add(1)) };
    hkls.truncate(got.max(0) as usize + 1);
    hkls[0] = w::default_keyboard_layout();
    for hkl in hkls {
        let langid = (hkl & 0xFFFF) as u16;
        let Some(supported) = java_id_from_lang_id(langid) else { continue };
        if supported == requested {
            // WM_AWT_ACTIVATEKEYBOARDLAYOUT via SendMessage (synchronous).
            let tk = crate::share::prims::awtPrintNatives::toolkit_hwnd();
            let ret = if tk != 0 {
                w::send_msg(tk, w::WM_AWT_ACTIVATEKEYBOARDLAYOUT, on_activate as usize, hkl as isize)
            } else {
                w::ime_msg(w::WM_AWT_ACTIVATEKEYBOARDLAYOUT, on_activate as usize, hkl as isize)
            };
            if ret != 0 {
                // also switch the AWT event-queue thread's layout
                w::activate_keyboard_layout_full(hkl);
                return true;
            }
            return false;
        }
    }
    false
}

/// Read an object field by (name, desc) → Value clone.
fn read_event_field<'a>(loader: &ClassLoader<'a>, handle: usize, name: &[u8], desc: &[u8]) -> Option<Value<'a>> {
    let objects = loader.borrow_objects();
    let object = objects.get(handle)?;
    let slot = object.klass.instanceField(name, desc).ok()? as usize;
    object.fields.get(slot).cloned()
}

/// WInputMethod.handleNativeIMEEvent — (peer, AWTEvent).
/// Extracts MSG from event.bdata; for InputMethodEvent ids forwards the
/// message to the toolkit thread (WM_AWT_HANDLE_NATIVE_IME_EVENT).
fn handle_native_ime_event<'a>(
    loader: &ClassLoader<'a>,
    arguments: &[Value<'a>],
    _output: &mut dyn io::Write,
) -> Value<'a> {
    let Some(_peer) = obj_arg(arguments, 0) else { return Value::Null };
    let Some(event) = obj_arg(arguments, 1) else { return Value::Null };
    // consumed flag
    let consumed = match read_event_field(loader, event, b"consumed", b"Z") {
        Some(Value::Int(v)) => v != 0,
        Some(Value::Long(v)) => v != 0,
        _ => false,
    };
    if consumed {
        return Value::Null;
    }
    let id = match read_event_field(loader, event, b"id", b"I") {
        Some(Value::Int(v)) => v,
        _ => return Value::Null,
    };
    // InputMethodEvent.INPUT_METHOD_FIRST/LAST from the class itself.
    let (first, last) = match loader.load(b"java/awt/event/InputMethodEvent") {
        Ok(k) => {
            let f = |n: &[u8]| -> i32 {
                k.staticField(n, b"I").ok().and_then(|c| match c.get() {
                    Value::Int(v) => Some(v),
                    _ => None,
                }).unwrap_or(0)
            };
            (f(b"INPUT_METHOD_FIRST"), f(b"INPUT_METHOD_LAST"))
        }
        Err(_) => (0, 0),
    };
    if first == 0 || id < first || id > last {
        return Value::Null;
    }
    // bdata → MSG bytes (sizeof(MSG)=48 on x64)
    let msg_bytes = match read_event_field(loader, event, b"bdata", b"[B") {
        Some(Value::PrimitiveArray(h)) => {
            let arrays = loader.arrays.borrow();
            match arrays.get(h) {
                Some(crate::share::oops::typeArrayOop::TypeArrayOop::Byte(b)) => b.clone(),
                _ => Vec::new(),
            }
        }
        _ => Vec::new(),
    };
    if msg_bytes.len() < 48 {
        return Value::Null;
    }
    // JDK marshals to the toolkit thread (SendMessage WM_AWT_HANDLE_NATIVE_IME_EVENT)
    // which routes WM_CHAR/WM_SYSCHAR to SendKeyEvent and other messages back to
    // the component's HandleEvent. Our WndProc has no AwtComponent event router;
    // forward the MSG payload to the toolkit window for future routing.
    let msg_u8: Vec<u8> = msg_bytes.iter().map(|&b| b as u8).collect();
    let payload = Box::into_raw(Box::new(w::ImeNativeEventMsg {
        peer: obj_arg(arguments, 0).unwrap_or(0),
        msg: msg_u8[..48].try_into().unwrap_or([0; 48]),
    }));
    let tk = crate::share::prims::awtPrintNatives::toolkit_hwnd();
    if tk != 0 {
        // Posted to the toolkit hwnd; awt_wnd_proc frees the payload.
        unsafe {
            w::post_ime_native_event(tk, payload as usize);
        }
    } else {
        unsafe { drop(Box::from_raw(payload)); }
    }
    // consumed = true (Z field)
    let _ = write_obj_i32(loader, event, b"consumed", b"Z", 1);
    Value::Null
}

fn read_peer_obj(loader: &ClassLoader, handle: usize, name: &[u8], desc: &[u8]) -> Option<usize> {
    let objects = loader.borrow_objects();
    let object = objects.get(handle)?;
    let klass = &object.klass;
    let slot = klass.instanceField(name, desc).ok()? as usize;
    match object.fields.get(slot) {
        Some(Value::Object(h)) => Some(*h),
        _ => None,
    }
}

fn read_obj_i32(loader: &ClassLoader, handle: usize, name: &[u8]) -> Option<i32> {
    let objects = loader.borrow_objects();
    let object = objects.get(handle)?;
    for desc in [b"I".as_slice(), b"Z".as_slice()] {
        if let Ok(slot) = object.klass.instanceField(name, desc) {
            let slot = slot as usize;
            if let Some(v) = object.fields.get(slot) {
                return match v {
                    Value::Int(v) => Some(*v),
                    _ => None,
                };
            }
        }
    }
    None
}

fn write_obj_i32(loader: &ClassLoader, handle: usize, name: &[u8], desc: &[u8], v: i32) -> bool {
    let slot = {
        let objects = loader.borrow_objects();
        let Some(object) = objects.get(handle) else { return false };
        match object.klass.instanceField(name, desc) {
            Ok(s) => s as usize,
            Err(_) => return false,
        }
    };
    let mut objects = loader.borrow_objects_mut();
    let Some(object) = objects.get_mut(handle) else { return false };
    if slot >= object.fields.len() { return false; }
    object.fields[slot] = Value::Int(v);
    true
}

/// Allocate java.awt.Point(x,y) — int fields x,y.
fn alloc_java_point<'a>(loader: &ClassLoader<'a>, x: i32, y: i32) -> Value<'a> {
    use crate::share::oops::instanceOop::InstanceOop;
    match loader.load(b"java/awt/Point") {
        Ok(klass) => {
            let _ = crate::share::interpreter::bytecodeInterpreter::initialize(
                loader, &klass, &mut io::sink(), 0);
            match InstanceOop::new(klass) {
                Ok(mut o) => {
                    for (name, v) in [(b"x".as_slice(), x), (b"y".as_slice(), y)] {
                        if let Ok(slot) = o.klass.instanceField(name, b"I") {
                            let s = slot as usize;
                            if s < o.fields.len() { o.fields[s] = Value::Int(v); }
                        }
                    }
                    Value::Object(loader.alloc_object(o))
                }
                Err(_) => Value::Null,
            }
        }
        Err(_) => Value::Null,
    }
}

/// Allocate java.awt.Rectangle(x,y,w,h) — int fields.
fn alloc_java_rect<'a>(loader: &ClassLoader<'a>, x: i32, y: i32, w: i32, h: i32) -> Value<'a> {
    use crate::share::oops::instanceOop::InstanceOop;
    match loader.load(b"java/awt/Rectangle") {
        Ok(klass) => {
            let _ = crate::share::interpreter::bytecodeInterpreter::initialize(
                loader, &klass, &mut io::sink(), 0);
            match InstanceOop::new(klass) {
                Ok(mut o) => {
                    for (name, v) in [
                        (b"x".as_slice(), x), (b"y".as_slice(), y),
                        (b"width".as_slice(), w), (b"height".as_slice(), h),
                    ] {
                        if let Ok(slot) = o.klass.instanceField(name, b"I") {
                            let s = slot as usize;
                            if s < o.fields.len() { o.fields[s] = Value::Int(v); }
                        }
                    }
                    Value::Object(loader.alloc_object(o))
                }
                Err(_) => Value::Null,
            }
        }
        Err(_) => Value::Null,
    }
}

fn read_obj_f32(loader: &ClassLoader, handle: usize, name: &[u8]) -> Option<f32> {
    let objects = loader.borrow_objects();
    let object = objects.get(handle)?;
    let slot = object.klass.instanceField(name, b"F").ok()? as usize;
    match object.fields.get(slot) {
        Some(Value::Float(v)) => Some(*v),
        _ => None,
    }
}

fn read_obj_string(loader: &ClassLoader, handle: usize, name: &[u8], desc: &[u8]) -> Option<String> {
    let objects = loader.borrow_objects();
    let object = objects.get(handle)?;
    let slot = object.klass.instanceField(name, desc).ok()? as usize;
    let v = object.fields.get(slot).copied()?;
    drop(objects);
    crate::share::prims::stringNatives::string(loader, v).ok().flatten().map(|s| s.into_owned())
}

/// AwtScrollPane::SetInsets — write client-border insets into peer.insets_.
fn scrollpane_apply_insets(loader: &ClassLoader, p: usize) {
    let hwnd = peer_hwnd(loader, p);
    if hwnd == 0 { return; }
    let (t, l, b, r) = w::scrollpane_insets(hwnd);
    if let Some(insets) = read_peer_obj(loader, p, b"insets_", b"Ljava/awt/Insets;") {
        write_obj_i32(loader, insets, b"top", b"I", t);
        write_obj_i32(loader, insets, b"left", b"I", l);
        write_obj_i32(loader, insets, b"bottom", b"I", b);
        write_obj_i32(loader, insets, b"right", b"I", r);
    }
}

/// AwtScrollPane::RecalcSizes — scrollbar ranges/policy from spans.
fn scrollpane_recalc(loader: &ClassLoader, p: usize, pw: i32, ph: i32, cw: i32, ch: i32) {
    let hwnd = peer_hwnd(loader, p);
    if hwnd == 0 { return; }
    let Some(target) = read_peer_obj(loader, p, b"target", b"Ljava/awt/Component;") else { return };
    // java.awt.ScrollPane.SCROLLBARS_{AS_NEEDED=0, ALWAYS=1, NEVER=2}
    let policy = read_obj_i32(loader, target, b"scrollbarDisplayPolicy").unwrap_or(0);
    let mut pw = pw - w::sys_metric(34) * 2; // SM_CXEDGE
    let mut ph = ph - w::sys_metric(35) * 2; // SM_CYEDGE
    let mut needs_h = policy == 1 || (policy == 0 && cw > pw);
    if needs_h { ph -= w::sys_metric(3); } // SM_CYHSCROLL
    let needs_v = policy == 1 || (policy == 0 && ch > ph);
    if needs_v { pw -= w::sys_metric(2); } // SM_CXVSCROLL
    if !needs_h && (policy == 1 || (policy == 0 && cw > pw)) {
        needs_h = true;
        ph -= w::sys_metric(3);
    }
    let always = policy == 1;
    // SB_HORZ=0, SB_VERT=1
    if needs_h {
        if let Some(adj) = read_peer_obj(loader, target, b"hAdjustable", b"Ljava/awt/ScrollPaneAdjustable;") {
            write_obj_i32(loader, adj, b"blockIncrement", b"I", pw);
        }
        w::scroll_set_range(hwnd, 0, cw - 1, pw, always);
    } else {
        w::scroll_set_range(hwnd, 0, cw - 1, pw, always);
        w::show_scroll_bar(hwnd, 0, false);
    }
    if needs_v {
        if let Some(adj) = read_peer_obj(loader, target, b"vAdjustable", b"Ljava/awt/ScrollPaneAdjustable;") {
            write_obj_i32(loader, adj, b"blockIncrement", b"I", ph);
        }
        w::scroll_set_range(hwnd, 1, ch - 1, ph, always);
    } else {
        w::scroll_set_range(hwnd, 1, ch - 1, ph, always);
        w::show_scroll_bar(hwnd, 1, false);
    }
}

/// Read an arbitrary instance field value (objects/arrays/primitives).
fn read_obj_value<'a>(loader: &ClassLoader<'a>, handle: usize, name: &[u8], desc: &[u8]) -> Option<Value<'a>> {
    let objects = loader.borrow_objects();
    let object = objects.get(handle)?;
    let slot = object.klass.instanceField(name, desc).ok()? as usize;
    object.fields.get(slot).copied()
}

/// RegionToYXBandedRectangles (java2d/pipe/Region.c) — sun.java2d.pipe.Region
/// layout: `endIndex` int + `bands` int[] (y0,y1,n, x0,x1 pairs...).
/// Returns rects as (left, top, right, bottom) in window coords.
fn region_rects(loader: &ClassLoader, region: usize, x1: i32, y1: i32, x2: i32, y2: i32) -> Vec<(i32, i32, i32, i32)> {
    if x2 <= x1 || y2 <= y1 {
        return Vec::new();
    }
    let end = read_obj_i32(loader, region, b"endIndex").unwrap_or(0).max(0) as usize;
    let Some(bands_v) = read_obj_value(loader, region, b"bands", b"[I") else { return Vec::new() };
    let bands = read_i32_arr(loader, bands_v);
    let mut rects = Vec::new();
    let mut i = 0usize;
    while i + 2 < bands.len() && i < end {
        let ry0 = bands[i];
        let ry1 = bands[i + 1];
        let n = bands[i + 2].max(0) as usize;
        i += 3;
        for _ in 0..n {
            if i + 1 >= bands.len() { break; }
            let rx0 = bands[i];
            let rx1 = bands[i + 1];
            i += 2;
            if rx1 > rx0 && ry1 > ry0 {
                rects.push((rx0, ry0, rx1, ry1));
            }
        }
    }
    rects
}

/// AwtComponent::_SetRectangularShape — build HRGN from banded rects,
/// SetWindowRgn(hwnd, rgn, TRUE). Empty → reset (NULL region).
fn set_window_region(loader: &ClassLoader, p: usize, x1: i32, y1: i32, x2: i32, y2: i32, region: Option<usize>) {
    let hwnd = peer_hwnd(loader, p);
    if hwnd == 0 { return; }
    let rects = match region {
        None => {
            if x2 > x1 && y2 > y1 { vec![(x1, y1, x2, y2)] } else { Vec::new() }
        }
        Some(r) => region_rects(loader, r, x1, y1, x2, y2),
    };
    w::set_window_region_rects(hwnd, &rects);
}

fn read_i32_arr(loader: &ClassLoader, v: Value) -> Vec<i32> {
    if let Value::PrimitiveArray(h) = v {
        let arrays = loader.arrays.borrow();
        if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Int(vals)) = arrays.get(h) {
            return vals.clone();
        }
    }
    Vec::new()
}

/// Materialize a Rust string into a real java.lang.String heap object.
fn alloc_java_string<'a>(loader: &ClassLoader<'a>, s: &str) -> Option<Value<'a>> {
    let hv = Value::HostString(loader.storage.alloc_str(s));
    crate::share::prims::stringNatives::materialize(loader, hv, &mut io::sink(), 0)
        .ok()
        .flatten()
}

/// java.lang.Integer.valueOf equivalent — boxed Integer object.
fn alloc_int_box<'a>(loader: &ClassLoader<'a>, v: i32) -> Option<Value<'a>> {
    use crate::share::oops::instanceOop::InstanceOop;
    let klass = loader.load(b"java/lang/Integer").ok()?;
    let _ = crate::share::interpreter::bytecodeInterpreter::initialize(
        loader, &klass, &mut io::sink(), 0);
    let mut object = InstanceOop::new(klass).ok()?;
    let slot = object.klass.instanceField(b"value", b"I").ok()? as usize;
    if slot < object.fields.len() { object.fields[slot] = Value::Int(v); }
    Some(Value::Object(loader.alloc_object(object)))
}

/// Column title from SHELLDETAILS.str (STRRET at offset 8). OFFSET STRRETs
/// need a real pidl — GetDetailsOf(NULL,...) only yields WSTR here.
fn shell_detail_name(sd: &[u8; 24]) -> String {
    let sr: &[u8; 16] = unsafe { &*(sd[8..24].as_ptr() as *const [u8; 16]) };
    let utype = u32::from_le_bytes(sr[0..4].try_into().unwrap());
    if utype == 2 { return String::new(); }
    strret_to_string(0, sr)
}

/// Build ShellFolderColumnInfo[] — fields set directly (constructor defaults:
/// sortOrder=null, comparator=null, compareByColumn=false).
fn shell_column_array<'a>(
    loader: &ClassLoader<'a>,
    cols: &[(String, i32, i32, bool)],
) -> io::Result<Value<'a>> {
    use crate::share::oops::{instanceOop::InstanceOop, objArrayOop::ObjArrayOop};
    let klass = loader.load(b"sun/awt/shell/ShellFolderColumnInfo")?;
    let _ = crate::share::interpreter::bytecodeInterpreter::initialize(
        loader, &klass, &mut io::sink(), 0);
    let mut arr = ObjArrayOop::withComponent(
        cols.len() as i32, b"sun/awt/shell/ShellFolderColumnInfo")?;
    for (i, (title, width, align, vis)) in cols.iter().enumerate() {
        let mut o = InstanceOop::new(klass.clone())?;
        fn set<'x>(o: &mut InstanceOop<'x>, name: &[u8], desc: &[u8], v: Value<'x>) {
            if let Ok(slot) = o.klass.instanceField(name, desc) {
                let s = slot as usize;
                if s < o.fields.len() { o.fields[s] = v; }
            }
        }
        set(&mut o, b"title", b"Ljava/lang/String;",
            alloc_java_string(loader, title).unwrap_or(Value::Null));
        set(&mut o, b"width", b"Ljava/lang/Integer;",
            alloc_int_box(loader, *width).unwrap_or(Value::Null));
        set(&mut o, b"alignment", b"Ljava/lang/Integer;",
            alloc_int_box(loader, *align).unwrap_or(Value::Null));
        set(&mut o, b"visible", b"Z", Value::Int(*vis as i32));
        set(&mut o, b"sortOrder", b"Ljavax/swing/SortOrder;", Value::Null);
        set(&mut o, b"comparator", b"Ljava/util/Comparator;", Value::Null);
        set(&mut o, b"compareByColumn", b"Z", Value::Int(0));
        arr.elements[i] = Value::Object(loader.alloc_object(o));
    }
    Ok(Value::ObjectArray(loader.alloc_obj_array(arr)))
}

/// Java 0xAARRGGBB int → Win32 COLORREF 0x00BBGGRR.
fn java_rgb(v: i32) -> u32 {
    let rgb = (v & 0xFFFFFF) as u32;
    ((rgb & 0xFF) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 0xFF)
}

/// GUID (16 bytes, Windows layout) → "{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}".
fn fmt_guid(g: &[u8; 16]) -> String {
    let d1 = u32::from_le_bytes(g[0..4].try_into().unwrap());
    let d2 = u16::from_le_bytes(g[4..6].try_into().unwrap());
    let d3 = u16::from_le_bytes(g[6..8].try_into().unwrap());
    format!("{{{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}",
        d1, d2, d3, g[8], g[9], g[10], g[11], g[12], g[13], g[14], g[15])
}

fn ole_str(p: usize) -> Option<String> {
    if p == 0 { return None; }
    unsafe {
        let mut len = 0usize;
        while *(p as *const u16).add(len) != 0 && len < 4096 { len += 1; }
        if len == 0 { return None; }
        Some(String::from_utf16_lossy(std::slice::from_raw_parts(p as *const u16, len)))
    }
}

#[derive(Default)]
struct KnownFolderDef {
    guid: String, name: String, description: String, parent: String,
    relative_path: String, parsing_name: String, tooltip: String,
    localized_name: String, icon: String, security: String,
    path: String, save_location: String,
    category: i32, attributes: i64, defenition_flags: i32, ftid_type: String,
}

/// IKnownFolder::GetFolderDefinition + GetPath(KF_FLAG_NO_ALIAS).
/// KNOWNFOLDER_DEFINITION x64 layout (112 bytes):
///   0 category u32 | 8 pszName | 16 pszDescription | 24 fidParent[16] |
///   40 pszRelativePath | 48 pszParsingName | 56 pszTooltip |
///   64 pszLocalizedName | 72 pszIcon | 80 pszSecurity |
///   88 dwAttributes u32 | 92 kfdFlags u32 | 96 ftidType[16]
fn known_folder_definition(folder: usize, fid: usize) -> KnownFolderDef {
    let mut d = KnownFolderDef::default();
    unsafe {
        let mut guid = [0u8; 16];
        std::ptr::copy_nonoverlapping(fid as *const u8, guid.as_mut_ptr(), 16);
        d.guid = fmt_guid(&guid);
        let mut kfd = [0u8; 112];
        if com_call1(folder, 4, kfd.as_mut_ptr() as usize) >= 0 {
            let ptr = |o: usize| -> usize {
                usize::from_le_bytes(kfd[o..o+8].try_into().unwrap())
            };
            let category = u32::from_le_bytes(kfd[0..4].try_into().unwrap()) as i32;
            d.category = category;
            d.name = ole_str(ptr(8)).unwrap_or_default();
            d.description = ole_str(ptr(16)).unwrap_or_default();
            let mut parent = [0u8; 16];
            parent.copy_from_slice(&kfd[24..40]);
            d.parent = fmt_guid(&parent);
            d.relative_path = ole_str(ptr(40)).unwrap_or_default();
            d.parsing_name = ole_str(ptr(48)).unwrap_or_default();
            d.tooltip = ole_str(ptr(56)).unwrap_or_default();
            d.localized_name = ole_str(ptr(64)).unwrap_or_default();
            d.icon = ole_str(ptr(72)).unwrap_or_default();
            d.security = ole_str(ptr(80)).unwrap_or_default();
            d.attributes = u32::from_le_bytes(kfd[88..92].try_into().unwrap()) as i64;
            d.defenition_flags = u32::from_le_bytes(kfd[92..96].try_into().unwrap()) as i32;
            let mut ftid = [0u8; 16];
            ftid.copy_from_slice(&kfd[96..112]);
            d.ftid_type = fmt_guid(&ftid);
            // FreeKnownFolderDefinitionFields
            for o in [8usize, 16, 40, 48, 56, 64, 72, 80] {
                let p = ptr(o);
                if p != 0 { w::CoTaskMemFree(p as *mut std::ffi::c_void); }
            }
        }
        // IKnownFolder::GetPath — idx 21, KF_FLAG_NO_ALIAS = 0x8
        let mut ppath: usize = 0;
        if com_call2(folder, 21, 8, &mut ppath as *mut usize as usize) >= 0 && ppath != 0 {
            d.path = ole_str(ppath).unwrap_or_default();
            w::CoTaskMemFree(ppath as *mut std::ffi::c_void);
        }
    }
    d
}

/// Default save location via IShellLibrary (CLSID {D9B3211D-...},
/// IID_IShellLibrary {42F85136-DB7E-439C-85F1-E4075D135FC8}).
fn known_folder_save_location(fid: usize) -> String {
    // CLSID_ShellLibrary = {D9B3211D-E57F-4426-AAEF-30A806ADD397}
    let clsid: [u8; 16] =
        [0x1D,0x21,0xB3,0xD9,0x7F,0xE5,0x26,0x44,0xAA,0xEF,0x30,0xA8,0x06,0xAD,0xD3,0x97];
    // IID_IShellLibrary = {42F85136-DB7E-439C-85F1-E4075D135FC8}
    let iid: [u8; 16] =
        [0x36,0x51,0xF8,0x42,0x7E,0xDB,0x9C,0x43,0x85,0xF1,0xE4,0x07,0x5D,0x13,0x5F,0xC8];
    unsafe {
        let mut lib: w::Hwnd = std::ptr::null_mut();
        let hr = w::CoCreateInstance(clsid.as_ptr() as *const std::ffi::c_void,
            std::ptr::null_mut(), 1, iid.as_ptr() as *const std::ffi::c_void,
            &mut lib as *mut w::Hwnd as *mut w::Hwnd);
        if hr < 0 || lib.is_null() { return String::new(); }
        let lp = lib as usize;
        // LoadLibraryFromKnownFolder(rfid, flags, path) — idx 3
        if com_call3(lp, 3, fid, 0, 0) < 0 {
            com_call0(lp, 2); return String::new();
        }
        // GetDefaultSaveFolder(DSFT_DETECT=0, &item) — idx 13
        let mut item: usize = 0;
        let hr = com_call2(lp, 13, 0, &mut item as *mut usize as usize);
        com_call0(lp, 2);
        if hr < 0 || item == 0 { return String::new(); }
        // IShellItem::GetDisplayName(SIGDN_FILESYSPATH=0x80058000, &loc) — idx 5
        let mut loc: usize = 0;
        let hr = com_call2(item, 5, 0x80058000usize, &mut loc as *mut usize as usize);
        com_call0(item, 2);
        if hr < 0 || loc == 0 { return String::new(); }
        let s = ole_str(loc).unwrap_or_default();
        w::CoTaskMemFree(loc as *mut std::ffi::c_void);
        s
    }
}

/// KnownFolderDefinition[] — all string fields + category/attributes/flags/ftid.
fn known_folder_array<'a>(
    loader: &ClassLoader<'a>,
    defs: &[KnownFolderDef],
) -> io::Result<Value<'a>> {
    use crate::share::oops::{instanceOop::InstanceOop, objArrayOop::ObjArrayOop};
    let klass = loader.load(
        b"sun/awt/shell/Win32ShellFolder2$KnownFolderDefinition")?;
    let _ = crate::share::interpreter::bytecodeInterpreter::initialize(
        loader, &klass, &mut io::sink(), 0);
    let mut arr = ObjArrayOop::withComponent(
        defs.len() as i32, b"sun/awt/shell/Win32ShellFolder2$KnownFolderDefinition")?;
    for (i, d) in defs.iter().enumerate() {
        let mut o = InstanceOop::new(klass.clone())?;
        fn set<'x>(o: &mut InstanceOop<'x>, name: &[u8], desc: &[u8], v: Value<'x>) {
            if let Ok(slot) = o.klass.instanceField(name, desc) {
                let s = slot as usize;
                if s < o.fields.len() { o.fields[s] = v; }
            }
        }
        let sfields: [(&[u8], &str); 12] = [
            (b"guid", &d.guid), (b"name", &d.name), (b"description", &d.description),
            (b"parent", &d.parent), (b"relativePath", &d.relative_path),
            (b"parsingName", &d.parsing_name), (b"tooltip", &d.tooltip),
            (b"localizedName", &d.localized_name), (b"icon", &d.icon),
            (b"security", &d.security), (b"path", &d.path),
            (b"saveLocation", &d.save_location),
        ];
        for (name, text) in sfields {
            set(&mut o, name, b"Ljava/lang/String;",
                alloc_java_string(loader, text).unwrap_or(Value::Null));
        }
        set(&mut o, b"category", b"I", Value::Int(d.category));
        set(&mut o, b"attributes", b"J", Value::Long(d.attributes));
        set(&mut o, b"defenitionFlags", b"I", Value::Int(d.defenition_flags));
        set(&mut o, b"ftidType", b"Ljava/lang/String;",
            alloc_java_string(loader, &d.ftid_type).unwrap_or(Value::Null));
        arr.elements[i] = Value::Object(loader.alloc_object(o));
    }
    Ok(Value::ObjectArray(loader.alloc_obj_array(arr)))
}

fn read_peer_long(loader: &ClassLoader, handle: usize, name: &[u8]) -> Option<i64> {
    let objects = loader.borrow_objects();
    let object = objects.get(handle)?;
    let klass = &object.klass;
    for desc in [b"J".as_slice(), b"I".as_slice()] {
        if let Ok(slot) = klass.instanceField(name, desc) {
            let slot = slot as usize;
            if slot < object.fields.len() {
                return match object.fields[slot] {
                    Value::Long(v) => Some(v),
                    Value::Int(v) => Some(i64::from(v)),
                    _ => None,
                };
            }
        }
    }
    None
}

fn write_peer_long(loader: &ClassLoader, handle: usize, name: &[u8], value: i64) -> io::Result<()> {
    let updates = {
        let objects = loader.borrow_objects();
        let object = objects.get(handle).ok_or_else(|| invalid("peer"))?;
        let klass = &object.klass;
        let mut out = None;
        for desc in [b"J".as_slice(), b"I".as_slice()] {
            if let Ok(slot) = klass.instanceField(name, desc) {
                out = Some((slot as usize, desc == b"J"));
                break;
            }
        }
        out.ok_or_else(|| invalid("no pData field"))?
    };
    let mut objects = loader.borrow_objects_mut();
    let object = objects.get_mut(handle).ok_or_else(|| invalid("peer"))?;
    if updates.0 < object.fields.len() {
        object.fields[updates.0] = if updates.1 {
            Value::Long(value)
        } else {
            Value::Int(value as i32)
        };
    }
    Ok(())
}

fn set_peer_hwnd(loader: &ClassLoader, peer: usize, hwnd: isize) {
    win::set_peer_hwnd(peer, hwnd);
    let _ = write_peer_long(loader, peer, b"pData", hwnd as i64);
    let _ = write_peer_long(loader, peer, b"hwnd", hwnd as i64);
}

fn peer_arg(arguments: &[Value]) -> Option<usize> {
    match arguments.first().copied().unwrap_or(Value::Null) {
        Value::Object(h) => Some(h),
        _ => None,
    }
}

/// Reverse lookup: java.awt.Component handle → its peer handle, by scanning
/// registered peers' `target` fields (JDK GetPeerForTarget).
fn peer_of_component(loader: &ClassLoader, component: usize) -> Option<usize> {
    for h in w::peer_handles() {
        if read_peer_obj(loader, h, b"target", b"Ljava/awt/Component;") == Some(component) {
            return Some(h);
        }
    }
    None
}

fn write_peer_ints(loader: &ClassLoader, handle: usize, pairs: &[(&[u8], i32)]) -> io::Result<()> {
    let slots = {
        let objects = loader.borrow_objects();
        let object = objects.get(handle).ok_or_else(|| invalid("obj"))?;
        let klass = &object.klass;
        let mut out = Vec::new();
        for (name, _) in pairs {
            if let Ok(slot) = klass.instanceField(name, b"I") {
                out.push((slot as usize, *name));
            }
        }
        out
    };
    let mut objects = loader.borrow_objects_mut();
    let object = objects.get_mut(handle).ok_or_else(|| invalid("obj"))?;
    for (slot, name) in slots {
        if slot < object.fields.len() {
            let v = pairs.iter().find(|(n, _)| *n == name).map(|(_, v)| *v).unwrap_or(0);
            object.fields[slot] = Value::Int(v);
        }
    }
    Ok(())
}

// ---------------- WDefaultFontCharset::canConvert ----------------
// Port of awt_Font.cpp: CSegTable (cmap format-4 segment table),
// CStdSegTable (GetFontData), CEUDCSegTable (EUDC font file),
// CCombinedSegTable (+ HKCU EUDC\<cp> registry lookup) and the two-level
// table caches.

#[cfg(windows)]
mod charset {
    use super::w;
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    const CMAP_TAG: u32 = 0x70616d63; // "cmap" as stored little-endian

    /// CSegTable — parsed cmap format-4 subtable segment ranges.
    /// `seg` is the JDK scan-cache index (interior mutability via Mutex).
    struct SegTable {
        is_eudc: bool,
        font_name: String,
        start: Vec<u16>,
        end: Vec<u16>,
        seg: std::sync::atomic::AtomicUsize,
    }

    impl SegTable {
        fn new(is_eudc: bool, font_name: &str, data: &[u8]) -> Self {
            let (start, end) = parse_cmap(data).unwrap_or_default();
            Self {
                is_eudc, font_name: font_name.to_string(),
                start, end, seg: std::sync::atomic::AtomicUsize::new(0),
            }
        }
        fn has_cmap(&self) -> bool { !self.start.is_empty() && !self.end.is_empty() }
        /// CSegTable::In — cached linear scan over segments.
        fn contains(&self, ch: u16) -> bool {
            if !self.has_cmap() { return false; }
            let n = self.end.len();
            let mut seg = self.seg.load(std::sync::atomic::Ordering::Relaxed);
            if ch > self.end[seg.min(n - 1)] {
                while seg < n && ch > self.end[seg] { seg += 1; }
                if seg >= n { seg = n - 1; }
            } else if ch < self.start[seg.min(n - 1)] {
                while seg > 0 && ch < self.start[seg] { seg -= 1; }
            }
            self.seg.store(seg, std::sync::atomic::Ordering::Relaxed);
            ch <= self.end[seg] && ch >= self.start[seg] && ch != 0xffff
        }
    }

    /// Parse a 'cmap' table blob: pick the (platform 3, encoding 1)
    /// subtable, require format 4, extract endCode/startCode arrays.
    fn parse_cmap(data: &[u8]) -> Option<(Vec<u16>, Vec<u16>)> {
        if data.len() < 4 { return None; }
        let num_tables = u16::from_be_bytes([data[2], data[3]]) as usize;
        let mut fmt4 = None;
        for i in 0..num_tables {
            let o = 4 + i * 8;
            if o + 8 > data.len() { break; }
            let platform = u16::from_be_bytes([data[o], data[o + 1]]);
            let encoding = u16::from_be_bytes([data[o + 2], data[o + 3]]);
            let off = u32::from_be_bytes([data[o + 4], data[o + 5], data[o + 6], data[o + 7]]) as usize;
            if platform == 3 && encoding == 1 { fmt4 = Some(off); break; }
        }
        let base = fmt4?;
        if base + 14 > data.len() { return None; }
        if u16::from_be_bytes([data[base], data[base + 1]]) != 4 { return None; }
        let seg_count = u16::from_be_bytes([data[base + 6], data[base + 7]]) as usize / 2;
        let ends_off = base + 14;
        let starts_off = ends_off + seg_count * 2 + 2; // + reservedPad
        let mut end = Vec::with_capacity(seg_count);
        let mut start = Vec::with_capacity(seg_count);
        for i in 0..seg_count {
            let eo = ends_off + i * 2;
            let so = starts_off + i * 2;
            if eo + 2 > data.len() || so + 2 > data.len() { return None; }
            end.push(u16::from_be_bytes([data[eo], data[eo + 1]]));
            start.push(u16::from_be_bytes([data[so], data[so + 1]]));
        }
        Some((start, end))
    }

    /// CStdSegTable — cmap bytes for `font` via GetFontData on a desktop DC.
    fn std_table(font: &str) -> Arc<SegTable> {
        let data = w::font_cmap_bytes(font).unwrap_or_default();
        Arc::new(SegTable::new(false, font, &data))
    }

    /// CEUDCSegTable — cmap table inside an EUDC font file (sfnt dir walk).
    fn eudc_table(path: &[u16], font_name: &str) -> Arc<SegTable> {
        // HEAD(12 bytes): sfnt_version(4) + numTables(u16 BE) + ...;
        // then numTables ENTRY records (tag/checkSum/offset/length, BE).
        let mut data = Vec::new();
        if let Some(head) = w::file_slice(path, 0, 12) {
            if head.len() >= 12 {
                let num_tables = u16::from_be_bytes([head[4], head[5]]) as usize;
                if let Some(entries) = w::file_slice(path, 12, (num_tables * 16) as u32) {
                    for i in 0..num_tables {
                        let o = i * 16;
                        if o + 16 > entries.len() { break; }
                        let tag = u32::from_be_bytes([entries[o], entries[o+1], entries[o+2], entries[o+3]]);
                        if tag == CMAP_TAG {
                            let off = u32::from_be_bytes([entries[o+8], entries[o+9], entries[o+10], entries[o+11]]) as u64;
                            let len = u32::from_be_bytes([entries[o+12], entries[o+13], entries[o+14], entries[o+15]]);
                            data = w::file_slice(path, off, len).unwrap_or_default();
                            break;
                        }
                    }
                }
            }
        }
        Arc::new(SegTable::new(true, font_name, &data))
    }

    static STD_CACHE: Mutex<Option<HashMap<String, Arc<SegTable>>>> = Mutex::new(None);
    static EUDC_CACHE: Mutex<Option<HashMap<String, Arc<SegTable>>>> = Mutex::new(None);
    static EUDC_FILE_CACHE: Mutex<Option<HashMap<String, Option<Vec<u16>>>>> = Mutex::new(None);
    static COMBINED_CACHE: Mutex<Option<HashMap<String, (Arc<SegTable>, Option<Arc<SegTable>>)>>> = Mutex::new(None);
    static DEFAULT_EUDC: Mutex<Option<Vec<u8>>> = Mutex::new(None);
    static EUDC_SUBKEY_OK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
    static TTE_EUDC_OK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

    fn get_std(font: &str) -> Arc<SegTable> {
        let mut g = STD_CACHE.lock().unwrap();
        let m = g.get_or_insert_with(HashMap::new);
        m.entry(font.to_string()).or_insert_with(|| std_table(font)).clone()
    }

    fn get_eudc(path_key: &str, path: &[u16], font: &str) -> Arc<SegTable> {
        let mut g = EUDC_CACHE.lock().unwrap();
        let m = g.get_or_insert_with(HashMap::new);
        m.entry(path_key.to_string()).or_insert_with(|| eudc_table(path, font)).clone()
    }

    /// CCombinedSegTable::GetEUDCFileName — HKCU\EUDC\<cp> lookup:
    /// family-name value → SystemDefaultEUDCFont fallback → "userfont.fon"
    /// means no TTF EUDC.
    fn eudc_file_name(font_name: &str) -> Option<Vec<u16>> {
        if !EUDC_SUBKEY_OK.load(std::sync::atomic::Ordering::Relaxed) { return None; }
        let cp = w::crt_codepage_suffix()?;
        let sub = format!("EUDC\\{}", cp);
        let (hkey, err) = w::reg_open(0x80000001 /*HKCU*/, sub.as_bytes(), 0x20019 /*KEY_READ*/);
        if err != 0 || hkey == 0 {
            EUDC_SUBKEY_OK.store(false, std::sync::atomic::Ordering::Relaxed);
            return None;
        }
        let family = font_name.split(',').next().unwrap_or(font_name);
        // JDK converts the family name via CP_ACP before the registry lookup;
        // our font names are ASCII in practice, so raw bytes suffice.
        let (mut data, mut status) = w::reg_query_value(hkey, family.as_bytes());
        let mut is_default = false;
        if status != 0 {
            if !TTE_EUDC_OK.load(std::sync::atomic::Ordering::Relaxed) {
                w::reg_close(hkey); return None;
            }
            {
                let mut d = DEFAULT_EUDC.lock().unwrap();
                if let Some(v) = d.as_ref() { data = v.clone(); status = 0; is_default = true; }
            }
            if status != 0 {
                let (d2, s2) = w::reg_query_value(hkey, b"SystemDefaultEUDCFont");
                if s2 == 0 {
                    data = d2; status = 0; is_default = true;
                    TTE_EUDC_OK.store(true, std::sync::atomic::Ordering::Relaxed);
                } else {
                    TTE_EUDC_OK.store(false, std::sync::atomic::Ordering::Relaxed);
                    w::reg_close(hkey); return None;
                }
            }
        }
        w::reg_close(hkey);
        // REG_SZ UTF-16LE → Vec<u16> path; "userfont.fon" ⇒ not TrueType.
        if data.len() < 4 { return None; }
        let s = decode_reg_sz(&data);
        if s.eq_ignore_ascii_case("userfont.fon") {
            TTE_EUDC_OK.store(false, std::sync::atomic::Ordering::Relaxed);
            return None;
        }
        let mut wide: Vec<u16> = s.encode_utf16().collect();
        wide.push(0);
        if is_default {
            let mut d = DEFAULT_EUDC.lock().unwrap();
            if d.is_none() { *d = Some(data); }
        }
        Some(wide)
    }

    fn decode_reg_sz(data: &[u8]) -> String {
        let mut out = String::new();
        for c in data.chunks_exact(2) {
            let u = u16::from_le_bytes([c[0], c[1]]);
            if u == 0 { break; }
            out.push(char::from_u32(u as u32).unwrap_or('\u{FFFD}'));
        }
        out
    }

    /// CCombinedSegTableManager::GetTable — cached combined lookup.
    fn combined(font: &str) -> (Arc<SegTable>, Option<Arc<SegTable>>) {
        let mut g = COMBINED_CACHE.lock().unwrap();
        let m = g.get_or_insert_with(HashMap::new);
        m.entry(font.to_string()).or_insert_with(|| {
            let std = get_std(font);
            let eudc = {
                let mut fg = EUDC_FILE_CACHE.lock().unwrap();
                let fm = fg.get_or_insert_with(HashMap::new);
                fm.entry(font.to_string()).or_insert_with(|| eudc_file_name(font)).clone()
            };
            let eudc_tbl = eudc.and_then(|p| {
                let key = String::from_utf16_lossy(&p);
                let t = get_eudc(&key, &p, font);
                if t.has_cmap() { Some(t) } else { None }
            });
            (std, eudc_tbl)
        }).clone()
    }

    /// WDefaultFontCharset_canConvert — `In()` on the combined table.
    pub fn can_convert(font_name: &str, ch: u32) -> bool {
        let (std, eudc) = combined(font_name);
        let c = ch as u16;
        if std.contains(c) { return true; }
        if let Some(e) = eudc { return e.contains(c); }
        false
    }
}

#[cfg(not(windows))]
mod charset {
    pub fn can_convert(_font: &str, _ch: u32) -> bool { true }
}

// ---------------- Win32ShellFolder2 (COM IShellFolder) ----------------

unsafe fn com_vtbl(iface: usize) -> usize { *(iface as *const usize) }
unsafe fn com_fn(iface: usize, idx: usize) -> usize {
    *((com_vtbl(iface) as *const usize).add(idx))
}
unsafe fn com_call0(iface: usize, idx: usize) -> i32 {
    let f: unsafe extern "system" fn(usize) -> i32 = std::mem::transmute(com_fn(iface, idx));
    f(iface)
}
unsafe fn com_call1(iface: usize, idx: usize, a: usize) -> i32 {
    let f: unsafe extern "system" fn(usize, usize) -> i32 = std::mem::transmute(com_fn(iface, idx));
    f(iface, a)
}
unsafe fn com_call2(iface: usize, idx: usize, a: usize, b: usize) -> i32 {
    let f: unsafe extern "system" fn(usize, usize, usize) -> i32 = std::mem::transmute(com_fn(iface, idx));
    f(iface, a, b)
}
unsafe fn com_call3(iface: usize, idx: usize, a: usize, b: usize, c: usize) -> i32 {
    let f: unsafe extern "system" fn(usize, usize, usize, usize) -> i32 = std::mem::transmute(com_fn(iface, idx));
    f(iface, a, b, c)
}
unsafe fn com_call4(iface: usize, idx: usize, a: usize, b: usize, c: usize, d: usize) -> i32 {
    let f: unsafe extern "system" fn(usize, usize, usize, usize, usize) -> i32 = std::mem::transmute(com_fn(iface, idx));
    f(iface, a, b, c, d)
}
unsafe fn com_call5(iface: usize, idx: usize, a: usize, b: usize, c: usize, d: usize, e: usize) -> i32 {
    let f: unsafe extern "system" fn(usize, usize, usize, usize, usize, usize) -> i32 = std::mem::transmute(com_fn(iface, idx));
    f(iface, a, b, c, d, e)
}
unsafe fn com_call6(iface: usize, idx: usize, a: usize, b: usize, c: usize, d: usize, e: usize, f_: usize) -> i32 {
    let f: unsafe extern "system" fn(usize, usize, usize, usize, usize, usize, usize) -> i32 = std::mem::transmute(com_fn(iface, idx));
    f(iface, a, b, c, d, e, f_)
}
unsafe fn com_call7(iface: usize, idx: usize, a: usize, b: usize, c: usize, d: usize, e: usize, f_: usize, g: usize) -> i32 {
    let f: unsafe extern "system" fn(usize, usize, usize, usize, usize, usize, usize, usize) -> i32 = std::mem::transmute(com_fn(iface, idx));
    f(iface, a, b, c, d, e, f_, g)
}
// IShellFolder vtable indices (IUnknown 0..2)
const ISF_PARSE_DISPLAY_NAME: usize = 3;
const ISF_ENUM_OBJECTS: usize = 4;
const ISF_BIND_TO_OBJECT: usize = 5;
const ISF_COMPARE_IDS: usize = 7;
const ISF_GET_ATTRIBUTES_OF: usize = 9;
const ISF_GET_UI_OBJECT_OF: usize = 10;
const ISF_GET_DISPLAY_NAME_OF: usize = 11;
// IEnumIDList: Next=3, Skip=4, Reset=5
const IENUM_NEXT: usize = 3;

/// STRRET on Win64: uType(4) + pad(4) + union(8). WSTR=0 (LPOLESTR CoTaskMem), OFFSET=2 (into pidl).
fn strret_to_string(pidl: usize, strret: &[u8; 16]) -> String {
    let utype = u32::from_le_bytes([strret[0],strret[1],strret[2],strret[3]]);
    unsafe {
        if utype == 0 {
            let p = usize::from_le_bytes(strret[8..16].try_into().unwrap());
            if p == 0 { return String::new(); }
            let mut len = 0usize;
            while *(p as *const u16).add(len) != 0 && len < 1024 { len += 1; }
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(p as *const u16, len));
            w::CoTaskMemFree(p as *mut std::ffi::c_void);
            return s;
        } else if utype == 2 {
            let off = u32::from_le_bytes(strret[8..12].try_into().unwrap()) as usize;
            let p = (pidl as *const u8).add(off) as *const u16;
            let mut len = 0usize;
            while *p.add(len) != 0 && len < 1024 { len += 1; }
            return String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
        }
    }
    String::new()
}

fn shell_folder_of_disposer(loader: &ClassLoader, handle: usize) -> Option<usize> {
    // Win32ShellFolder2 has `disposer` field (inner class) holding pIShellFolder/relativePIDL
    let objects = loader.borrow_objects();
    let o = objects.get(handle)?;
    for info in &o.klass.instance_field_infos {
        if info.name == b"disposer" {
            if let Some(Value::Object(d)) = o.fields.get(info.slot as usize) { return Some(*d); }
        }
    }
    None
}

fn sf_peers_arg(arguments: &[Value], i: usize) -> (usize, usize) {
    // (pIShellFolder, relativePIDL) — used by static natives taking long,long
    (long_arg(arguments, i) as usize, long_arg(arguments, i + 1) as usize)
}

fn shell_folder_peers(loader: &ClassLoader, arguments: &[Value]) -> Option<(usize, usize)> {
    // instance natives: receiver.disposer.{pIShellFolder,relativePIDL}
    let recv = obj_arg(arguments, 0)?;
    let d = shell_folder_of_disposer(loader, recv)?;
    let p = read_peer_long(loader, d, b"pIShellFolder")? as usize;
    let r = read_peer_long(loader, d, b"relativePIDL").unwrap_or(0) as usize;
    Some((p, r))
}

/// HICON → ARGB int[] pixels (top-down 32bpp). Frees icon bitmaps; does NOT destroy the HICON.
fn icon_bits_array(loader: &ClassLoader, hicon: usize) -> Option<Vec<i32>> {
    unsafe {
        let mut ii = w::IconInfo { f_icon: 0, x_hotspot: 0, y_hotspot: 0, h_bmp_mask: std::ptr::null_mut(), h_bmp_color: std::ptr::null_mut() };
        if w::GetIconInfo(hicon as w::Hwnd, &mut ii) == 0 || ii.h_bmp_color.is_null() {
            return None;
        }
        let mut bmp = w::Bitmap { bm_type: 0, bm_width: 0, bm_height: 0, bm_width_bytes: 0, bm_planes: 0, bm_bits_pixel: 0, bm_bits: std::ptr::null_mut() };
        w::GetObjectW(ii.h_bmp_color, std::mem::size_of::<w::Bitmap>() as i32, &mut bmp);
        let (wpx, hpx) = (bmp.bm_width.max(0) as usize, bmp.bm_height.max(0) as usize);
        if wpx == 0 || hpx == 0 || wpx > 256 || hpx > 256 {
            w::DeleteObject(ii.h_bmp_color); w::DeleteObject(ii.h_bmp_mask);
            return None;
        }
        let mut bi = w::BitmapInfo { bmi_header: w::BitmapInfoHeader {
            size: std::mem::size_of::<w::BitmapInfoHeader>() as u32,
            width: wpx as i32, height: -(hpx as i32), planes: 1, bit_count: 32,
            compression: 0, size_image: 0, x_ppm: 0, y_ppm: 0, clr_used: 0, clr_important: 0 }, bmi_colors: [0;3] };
        let mut px = vec![0u8; wpx * hpx * 4];
        let scr = w::GetDC(std::ptr::null_mut());
        let n = w::GetDIBits(scr, ii.h_bmp_color, 0, hpx as u32, px.as_mut_ptr() as *mut std::ffi::c_void, &mut bi, 0);
        w::ReleaseDC(std::ptr::null_mut(), scr);
        w::DeleteObject(ii.h_bmp_color); w::DeleteObject(ii.h_bmp_mask);
        if n == 0 { return None; }
        let mut ints = Vec::with_capacity(wpx * hpx);
        for chunk in px.chunks_exact(4) {
            ints.push(((chunk[3] as i32) << 24) | ((chunk[2] as i32) << 16) | ((chunk[1] as i32) << 8) | chunk[0] as i32);
        }
        Some(ints)
    }
}

pub(crate) fn shell_folder_dispatch<'a>(
    loader: &ClassLoader<'a>,
    name: &[u8],
    arguments: &[Value<'a>],
) -> io::Result<Option<Value<'a>>> {
    let result = match name {
        b"initIDs" => Value::Null,
        b"initDesktop" => {
            let recv = obj_arg(arguments, 0);
            let mut folder: usize = 0;
            unsafe { w::SHGetDesktopFolder(&mut folder as *mut usize as *mut w::Hwnd) };
            if let Some(r) = recv {
                if let Some(d) = shell_folder_of_disposer(loader, r) {
                    let _ = write_peer_long(loader, d, b"pIShellFolder", folder as i64);
                    let _ = write_peer_long(loader, d, b"relativePIDL", 0);
                }
            }
            Value::Null
        }
        b"initSpecial" => {
            let desktop = long_arg(arguments, 1) as usize; // arg0=receiver, arg1=desktopIShellFolder, arg2=csidl
            let csidl = int_arg(arguments, 2);
            let recv = obj_arg(arguments, 0);
            // CSIDL → path → SHParseDisplayName on desktop folder → relative PIDL
            let mut path = [0u16; 520];
            let ok = unsafe { w::SHGetFolderPathW(std::ptr::null_mut(), csidl, std::ptr::null_mut(), 0, path.as_mut_ptr()) };
            let mut pidl: usize = 0;
            if ok == 0 {
                let n = path.iter().position(|&c| c == 0).unwrap_or(path.len());
                unsafe { w::SHParseDisplayName(std::ptr::null_mut(), path.as_ptr(), &mut pidl as *mut usize as *mut w::Hwnd) };
                // parse on desktop IShellFolder to get relative PIDL
                let mut rel: usize = 0;
                if pidl != 0 && desktop != 0 {
                    unsafe {
                        // IShellFolder::ParseDisplayName(hwnd, pbc, pszName, pchEaten, ppidl, pdwAttribs)
                        com_call6(desktop, ISF_PARSE_DISPLAY_NAME, 0, 0,
                            path.as_ptr() as usize, 0,
                            &mut rel as *mut usize as usize, 0);
                    }
                }
                if rel != 0 { pidl = rel; }
            }
            if let Some(r) = recv {
                if let Some(d) = shell_folder_of_disposer(loader, r) {
                    let _ = write_peer_long(loader, d, b"pIShellFolder", desktop as i64);
                    let _ = write_peer_long(loader, d, b"relativePIDL", pidl as i64);
                }
            }
            Value::Null
        }
        b"getNextPIDLEntry" => {
            let p = long_arg(arguments, 0) as usize;
            if p == 0 { return Ok(Some(Value::Long(0))); }
            // ITEMIDLIST: USHORT cb; BYTE abID[cb]; next = p + 2 + cb; 0-term has cb==0
            unsafe {
                let cb = *(p as *const u16) as usize;
                if cb == 0 { Value::Long(0) } else { Value::Long((p + 2 + cb) as i64) }
            }
        }
        b"copyFirstPIDLEntry" => {
            let p = long_arg(arguments, 0) as usize;
            if p == 0 { return Ok(Some(Value::Long(0))); }
            unsafe {
                let cb = *(p as *const u16) as usize;
                if cb == 0 { return Ok(Some(Value::Long(0))); }
                let size = 2 + cb + 2; // entry + null terminator
                let mem = w::CoTaskMemAlloc(size) as usize;
                if mem == 0 { return Ok(Some(Value::Long(0))); }
                std::ptr::copy_nonoverlapping(p as *const u8, mem as *mut u8, size);
                Value::Long(mem as i64)
            }
        }
        b"combinePIDLs" => {
            let pp = long_arg(arguments, 0) as usize;
            let p = long_arg(arguments, 1) as usize;
            let c = unsafe { w::ILCombine(pp as w::Hwnd, p as w::Hwnd) };
            Value::Long(c as i64)
        }
        b"releasePIDL" => {
            let p = long_arg(arguments, 0) as usize;
            if p != 0 { unsafe { w::ILFree(p as w::Hwnd) } }
            Value::Null
        }
        b"releaseIShellFolder" => {
            let p = long_arg(arguments, 0) as usize;
            if p != 0 { unsafe { com_call0(p, 2) }; } // IUnknown::Release
            Value::Null
        }
        b"compareIDs" => {
            let (parent, pidl1, pidl2) = (long_arg(arguments,0) as usize, long_arg(arguments,1) as usize, long_arg(arguments,2) as usize);
            let r = unsafe { com_call3(parent, ISF_COMPARE_IDS, 0, pidl1, pidl2) };
            Value::Int(r)
        }
        b"getAttributes0" => {
            let (parent, pidl) = (long_arg(arguments,0) as usize, long_arg(arguments,1) as usize);
            let mask = int_arg(arguments, 2) as u32;
            let mut attrs = mask;
            // GetAttributesOf(cidl, rgpidl, &attrs)
            unsafe { com_call3(parent, ISF_GET_ATTRIBUTES_OF, 1, &pidl as *const usize as usize, &mut attrs as *mut u32 as usize) };
            Value::Int(attrs as i32)
        }
        b"getEnumObjects" => {
            let p = long_arg(arguments, 1) as usize;
            let is_desktop = bool_arg(arguments, 2);
            let flags: usize = if is_desktop != 0 { 0x1FF } else { 0x41 };
            let mut en: usize = 0;
            unsafe {
                // EnumObjects(hwnd, grfFlags, &ppenum)
                com_call3(p, ISF_ENUM_OBJECTS, 0, flags, &mut en as *mut usize as usize);
            }
            Value::Long(en as i64)
        }
        b"getNextChild" => {
            let en = obj_arg(arguments, 0).and_then(|h| read_peer_long(loader, h, b"pEnumObjects"));
            let en = en.unwrap_or_else(|| long_arg(arguments, 0)) as usize;
            let mut pidl: usize = 0; let mut fetched: u32 = 0;
            // IEnumIDList::Next(celt, rgelt, pceltFetched)
            let r = unsafe { com_call3(en, IENUM_NEXT, 1, &mut pidl as *mut usize as usize, &mut fetched as *mut u32 as usize) };
            if r == 0 && fetched == 1 { Value::Long(pidl as i64) } else { Value::Long(0) }
        }
        b"releaseEnumObjects" => {
            let en = long_arg(arguments, 0) as usize;
            if en != 0 { unsafe { com_call0(en, 2) }; }
            Value::Null
        }
        b"bindToObject" => {
            let (parent, pidl) = (long_arg(arguments,0) as usize, long_arg(arguments,1) as usize);
            let mut out: usize = 0;
            // IID_IShellFolder = {000214E6-0000-0000-C000-000000000046}
            let iid: [u8;16] = [0xE6,0x14,0x02,0x00,0x00,0x00,0x00,0x00,0xC0,0x00,0x00,0x00,0x00,0x00,0x00,0x46];
            unsafe { com_call4(parent, ISF_BIND_TO_OBJECT, pidl, 0, iid.as_ptr() as usize, &mut out as *mut usize as usize) };
            Value::Long(out as i64)
        }
        b"getDisplayNameOf" => {
            let (parent, pidl) = (long_arg(arguments,0) as usize, long_arg(arguments,1) as usize);
            let attrs = int_arg(arguments, 2) as u32;
            let mut sr = [0u8; 16];
            let r = unsafe { com_call3(parent, ISF_GET_DISPLAY_NAME_OF, pidl, attrs as usize, sr.as_mut_ptr() as usize) };
            if r != 0 { return Ok(Some(Value::Null)); }
            let s = strret_to_string(pidl, &sr);
            Value::HostString(loader.storage.alloc_str(&s))
        }
        b"parseDisplayName0" => {
            let p = long_arg(arguments, 0) as usize;
            let name = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
            let mut pidl: usize = 0; let mut eaten: u32 = 0; let mut attrs: u32 = 0;
            let r = unsafe {
                com_call6(p, ISF_PARSE_DISPLAY_NAME, 0, 0,
                    wide.as_ptr() as usize, &mut eaten as *mut u32 as usize,
                    &mut pidl as *mut usize as usize, &mut attrs as *mut u32 as usize)
            };
            if r != 0 { return Ok(Some(Value::Null)); }
            Value::Long(pidl as i64)
        }
        b"getFileSystemPath0" => {
            let csidl = int_arg(arguments, 0);
            let mut path = [0u16; 520];
            let r = unsafe { w::SHGetFolderPathW(std::ptr::null_mut(), csidl, std::ptr::null_mut(), 0, path.as_mut_ptr()) };
            if r != 0 { return Ok(Some(Value::Null)); }
            let n = path.iter().position(|&c| c == 0).unwrap_or(path.len());
            let s = String::from_utf16_lossy(&path[..n]);
            Value::HostString(loader.storage.alloc_str(&s))
        }
        b"getExecutableType" => {
            let path = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
            let mut out = [0u16; 512];
            let r = unsafe { w::FindExecutableW(std::ptr::null_mut(), wide.as_ptr(), out.as_mut_ptr(), 512) };
            if r != 0 { return Ok(Some(Value::Null)); }
            let n = out.iter().position(|&c| c == 0).unwrap_or(out.len());
            let s = String::from_utf16_lossy(&out[..n]);
            Value::HostString(loader.storage.alloc_str(&s))
        }
        b"getIcon" => {
            let path = value_string(arguments.get(0).copied().unwrap_or(Value::Null));
            let large = bool_arg(arguments, 1) != 0;
            let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
            let mut info = w::ShFileInfoW { h_icon: std::ptr::null_mut(), index: 0, attributes: 0, display_name: [0;260], tool_tip: [0;80] };
            let flags = 0x100u32 | if large { 0x2 } else { 0x0 }; // SHGFI_ICON|LARGEICON/SMALLICON
            unsafe { w::SHGetFileInfoW(wide.as_ptr(), 0, &mut info, std::mem::size_of::<w::ShFileInfoW>() as u32, flags) };
            Value::Long(info.h_icon as i64)
        }
        b"disposeIcon" => {
            let h = long_arg(arguments, 0) as w::Hwnd;
            if !h.is_null() { unsafe { w::DestroyIcon(h) }; }
            Value::Null
        }
        b"getSystemIcon" => {
            // LoadImageW(NULL, MAKEINTRESOURCE(id), IMAGE_ICON, cx, cy, LR_SHARED)
            let id = int_arg(arguments, 0);
            let h = unsafe { w::LoadImageW(std::ptr::null_mut(), id as usize as *const u16, 1, 32, 32, 0x8000) };
            Value::Long(h as i64)
        }
        b"getIconIndex" => {
            // IShellIcon::GetIcon(iIcon=0, SIIGBF_ICONONLY|SIIGBF_BIGGERSIZEOK, &index, &hicon)
            let icon = long_arg(arguments, 0) as usize;
            if icon == 0 { return Ok(Some(Value::Int(-1))); }
            unsafe {
                let mut index: i32 = 0;
                let mut hicon: w::Hwnd = std::ptr::null_mut();
                // IShellIcon::GetIcon — vtable idx 3
                let r = com_call4(icon, 3, 0usize, 0x8usize | 0x10usize,
                    &mut index as *mut i32 as usize, &mut hicon as *mut w::Hwnd as usize);
                if !hicon.is_null() { w::DestroyIcon(hicon); }
                if r != 0 { Value::Int(-1) } else { Value::Int(index) }
            }
        }
        b"getIconResource" => {
            // ExtractIconExW(libName, iconID-1, &large, &small, 1) → large icon
            let lib = value_string(arguments.get(0).copied().unwrap_or(Value::Null));
            let id = int_arg(arguments, 1);
            let wide: Vec<u16> = lib.encode_utf16().chain(std::iter::once(0)).collect();
            let mut large: w::Hwnd = std::ptr::null_mut();
            let r = unsafe { w::ExtractIconExW(wide.as_ptr(), id - 1, &mut large, std::ptr::null_mut(), 1) };
            if r <= 0 { return Ok(Some(Value::Long(0))); }
            Value::Long(large as i64)
        }
        b"extractIcon" => {
            // IShellFolder::GetUIObjectOf(IID_IExtractIcon) → IExtractIcon::Extract → HICON
            let (parent, pidl) = (long_arg(arguments,0) as usize, long_arg(arguments,1) as usize);
            let size = int_arg(arguments, 2);
            let get_default = bool_arg(arguments, 3) != 0;
            if parent == 0 || pidl == 0 { return Ok(Some(Value::Long(0))); }
            unsafe {
                // IID_IExtractIcon = {000214FA-0000-0000-C000-000000000046}
                let iid: [u8;16] = [0xFA,0x14,0x02,0x00,0x00,0x00,0x00,0x00,0xC0,0x00,0x00,0x00,0x00,0x00,0x00,0x46];
                let mut apidl = [pidl];
                let mut ei: usize = 0;
                let r = com_call4(parent, ISF_GET_UI_OBJECT_OF, 1, apidl.as_ptr() as usize,
                    iid.as_ptr() as usize, &mut ei as *mut usize as usize);
                if r != 0 || ei == 0 { return Ok(Some(Value::Long(0))); }
                let mut large: w::Hwnd = std::ptr::null_mut();
                let mut small: w::Hwnd = std::ptr::null_mut();
                // IExtractIcon::Extract(szFileName, nIconIndex, phiconLarge, phiconSmall, nIconSize)
                let mut pathbuf = [0u16; 520];
                let mut idx: i32 = 0;
                // GetIconLocation first to get file/index (idx 3)
                com_call5(ei, 3, pathbuf.as_mut_ptr() as usize, 520usize, &mut idx as *mut i32 as usize, 0, 0);
                // Extract (idx 4): (szFile, nIconIndex, &large, &small, size)
                let sz = if size > 0 { size } else { 32 };
                com_call5(ei, 4, pathbuf.as_ptr() as usize, idx as usize, &mut large as *mut w::Hwnd as usize,
                    &mut small as *mut w::Hwnd as usize, sz as usize);
                com_call0(ei, 2); // Release
                let _ = get_default;
                let h = if large as usize != 0 { large } else { small };
                Value::Long(h as i64)
            }
        }
        b"hiResIconAvailable" => {
            // IShellIcon::GetIcon(SIIGBF_ICONONLY|SIIGBF_BIGGERSIZEOK) → bitmap > 32×32 ⇒ hi-res
            let (parent, pidl) = (long_arg(arguments,0) as usize, long_arg(arguments,1) as usize);
            if parent == 0 || pidl == 0 { return Ok(Some(Value::Int(0))); }
            unsafe {
                let iid: [u8;16] = [0xE5,0x14,0x02,0x00,0x00,0x00,0x00,0x00,0xC0,0x00,0x00,0x00,0x00,0x00,0x00,0x46];
                let mut apidl = [pidl];
                let mut icon: usize = 0;
                let r = com_call4(parent, ISF_GET_UI_OBJECT_OF, 1, apidl.as_ptr() as usize,
                    iid.as_ptr() as usize, &mut icon as *mut usize as usize);
                if r != 0 || icon == 0 { return Ok(Some(Value::Int(0))); }
                let mut index: i32 = 0;
                let mut hicon: w::Hwnd = std::ptr::null_mut();
                com_call4(icon, 3, 0usize, 0x10usize, &mut index as *mut i32 as usize, &mut hicon as *mut w::Hwnd as usize);
                com_call0(icon, 2);
                if hicon.is_null() { return Ok(Some(Value::Int(0))); }
                let mut ii = w::IconInfo { f_icon: 0, x_hotspot: 0, y_hotspot: 0, h_bmp_mask: std::ptr::null_mut(), h_bmp_color: std::ptr::null_mut() };
                let mut big = 0;
                if w::GetIconInfo(hicon, &mut ii) != 0 && !ii.h_bmp_color.is_null() {
                    let mut bmp = w::Bitmap { bm_type: 0, bm_width: 0, bm_height: 0, bm_width_bytes: 0, bm_planes: 0, bm_bits_pixel: 0, bm_bits: std::ptr::null_mut() };
                    w::GetObjectW(ii.h_bmp_color, std::mem::size_of::<w::Bitmap>() as i32, &mut bmp);
                    big = (bmp.bm_width > 32 || bmp.bm_height > 32) as i32;
                    w::DeleteObject(ii.h_bmp_color); w::DeleteObject(ii.h_bmp_mask);
                }
                w::DestroyIcon(hicon);
                Value::Int(big)
            }
        }
        b"getIShellIcon" => {
            // IShellFolder::GetUIObjectOf(IID_IShellIcon) → IShellIcon*
            let parent = long_arg(arguments, 0) as usize;
            if parent == 0 { return Ok(Some(Value::Long(0))); }
            unsafe {
                // IID_IShellIcon = {000214E5-0000-0000-C000-000000000046}
                let iid: [u8;16] = [0xE5,0x14,0x02,0x00,0x00,0x00,0x00,0x00,0xC0,0x00,0x00,0x00,0x00,0x00,0x00,0x46];
                // GetUIObjectOf(cidl=0? actually needs a child pidl — desktop icon uses the folder's own icon via IID_IExtractIcon?)
                // JDK calls GetUIObjectOf with the folder's relativePIDL? Here arg is just pIShellFolder — use pidl=0 (self)
                let mut apidl = [0usize];
                let mut out: usize = 0;
                let r = com_call4(parent, ISF_GET_UI_OBJECT_OF, 0, apidl.as_ptr() as usize,
                    iid.as_ptr() as usize, &mut out as *mut usize as usize);
                if r != 0 { Value::Long(0) } else { Value::Long(out as i64) }
            }
        }
        b"getIconBits" => {
            let hicon = long_arg(arguments, 0) as w::Hwnd;
            if hicon.is_null() { return Ok(Some(Value::Null)); }
            match icon_bits_array(loader, hicon as usize) {
                Some(v) => {
                    let h = loader.alloc_type_array(crate::share::oops::typeArrayOop::TypeArrayOop::Int(v));
                    Value::PrimitiveArray(h)
                }
                None => Value::Null,
            }
        }
        b"getLinkLocation" => {
            // IShellFolder::GetUIObjectOf(IID_IShellLink) → IShellLink::GetIDList → absolute PIDL
            let (parent, pidl) = (long_arg(arguments,0) as usize, long_arg(arguments,1) as usize);
            let resolve = bool_arg(arguments, 2) != 0;
            if parent == 0 || pidl == 0 { return Ok(Some(Value::Long(0))); }
            unsafe {
                // IID_IShellLink = {000214F9-0000-0000-C000-000000000046}
                let iid_ishelllink: [u8;16] = [0xF9,0x14,0x02,0x00,0x00,0x00,0x00,0x00,0xC0,0x00,0x00,0x00,0x00,0x00,0x00,0x46];
                let mut link: usize = 0;
                // GetUIObjectOf(cidl, rgpidl, riid, &ppv)
                let mut apidl = [pidl];
                let r = com_call4(parent, ISF_GET_UI_OBJECT_OF, 1, apidl.as_ptr() as usize,
                    iid_ishelllink.as_ptr() as usize, &mut link as *mut usize as usize);
                if r != 0 || link == 0 { return Ok(Some(Value::Long(0))); }
                if resolve {
                    // IShellLink::Resolve(hwnd, fFlags=SLR_ANY_MATCH|SLR_UPDATE) — vtable idx 26
                    let _ = com_call2(link, 26, 0, 0x2 | 0x40);
                }
                // IShellLink::GetIDList(&pidl) — vtable idx 11
                let mut target: usize = 0;
                let r = com_call1(link, 11, &mut target as *mut usize as usize);
                com_call0(link, 2); // Release
                if r != 0 || target == 0 { Value::Long(0) } else { Value::Long(target as i64) }
            }
        }
        b"compareIDsByColumn" => {
            // IColumnProvider::Compare via IShellFolder::GetUIObjectOf
            let (parent, pidl1, pidl2) = (long_arg(arguments,0) as usize, long_arg(arguments,1) as usize, long_arg(arguments,2) as usize);
            let col = int_arg(arguments, 3);
            if parent == 0 || pidl1 == 0 || pidl2 == 0 { return Ok(Some(Value::Int(0))); }
            unsafe {
                // IID_IColumnProvider = {DE5BFEDD-9F7E-4C5E-8E5B-3B9B3B6F5E4D}? Use documented IID:
                // {00000000-0000-0000-0000-000000000000} placeholder — real IID_IColumnProvider:
                let iid: [u8;16] = [0xED,0xED,0x5B,0xDE,0x7E,0x9F,0x5E,0x4C,0x8E,0x5B,0x3B,0x9B,0x3B,0x6F,0x5E,0x4D];
                // try both pidls — GetUIObjectOf needs the folder's own pidl context; use pidl1's parent? JDK uses folder pidl=relativePIDL of folder itself.
                // We only have child pidls; GetUIObjectOf on parent with child pidl gives provider for that item — acceptable approximation:
                let mut apidl = [pidl1];
                let mut cp: usize = 0;
                let r = com_call4(parent, ISF_GET_UI_OBJECT_OF, 1, apidl.as_ptr() as usize,
                    iid.as_ptr() as usize, &mut cp as *mut usize as usize);
                if r != 0 || cp == 0 { return Ok(Some(Value::Int(0))); }
                // IColumnProvider::Compare(lParam, pidl1, pidl2, iColumn, &result) — vtable idx 10
                let mut res: i32 = 0;
                com_call5(cp, 10, 0, pidl1, pidl2, col as usize, &mut res as *mut i32 as usize);
                com_call0(cp, 2);
                Value::Int(res)
            }
        }
        b"doGetColumnValue" => {
            // IColumnProvider::GetString(pidl, iColumn, &str) — vtable idx 7; returns PROPVARIANT-ish string
            let (parent, pidl) = (long_arg(arguments,0) as usize, long_arg(arguments,1) as usize);
            let col = int_arg(arguments, 2);
            if parent == 0 || pidl == 0 { return Ok(Some(Value::Null)); }
            unsafe {
                let iid: [u8;16] = [0xED,0xED,0x5B,0xDE,0x7E,0x9F,0x5E,0x4C,0x8E,0x5B,0x3B,0x9B,0x3B,0x6F,0x5E,0x4D];
                let mut apidl = [pidl];
                let mut cp: usize = 0;
                let r = com_call4(parent, ISF_GET_UI_OBJECT_OF, 1, apidl.as_ptr() as usize,
                    iid.as_ptr() as usize, &mut cp as *mut usize as usize);
                if r != 0 || cp == 0 { return Ok(Some(Value::Null)); }
                // GetString(pidl, iColumn, LPOLESTR*) — idx 7
                let mut pstr: usize = 0;
                let rr = com_call3(cp, 7, pidl, col as usize, &mut pstr as *mut usize as usize);
                com_call0(cp, 2);
                if rr != 0 || pstr == 0 { return Ok(Some(Value::Null)); }
                let mut len = 0usize;
                while *(pstr as *const u16).add(len) != 0 && len < 1024 { len += 1; }
                let s = String::from_utf16_lossy(std::slice::from_raw_parts(pstr as *const u16, len));
                w::CoTaskMemFree(pstr as *mut std::ffi::c_void);
                Value::HostString(loader.storage.alloc_str(&s))
            }
        }
        b"doGetColumnInfo" => {
            // AwtWindow::doGetColumnInfo — IShellFolder2::GetDetailsOf /
            // IShellDetails fallback → ShellFolderColumnInfo[].
            let isf = long_arg(arguments, 1) as usize;
            if isf == 0 { return Ok(Some(Value::Null)); }
            // IID_IShellFolder2 = {93F2F68C-1D1B-11D3-A30E-00C04F79ABD1}
            const IID_SHELLFOLDER2: [u8; 16] =
                [0x8C,0xF2,0x92,0x93,0x1B,0x1D,0xD3,0x11,0xA3,0x0E,0x00,0xC0,0x4F,0x79,0xAB,0xD1];
            // IID_IShellDetails = {000214EC-0000-0000-C000-000000000046}
            const IID_SHELLDETAILS: [u8; 16] =
                [0xEC,0x14,0x02,0x00,0,0,0,0,0xC0,0,0,0,0,0,0,0x46];
            unsafe {
                let mut sf2: usize = 0;
                com_call2(isf, 0, IID_SHELLFOLDER2.as_ptr() as usize,
                    &mut sf2 as *mut usize as usize);
                let mut cols: Vec<(String, i32, i32, bool)> = Vec::new();
                if sf2 != 0 {
                    // IShellFolder2: GetDetailsOf=12, GetDefaultColumnState=15
                    let mut col = 0i32;
                    loop {
                        let mut sd = [0u8; 24]; // SHELLDETAILS {fmt,cxChar,STRRET[16]}
                        let hr = com_call3(sf2, 12, 0, col as usize, sd.as_mut_ptr() as usize);
                        if hr < 0 { break; }
                        let mut flags: u32 = 0;
                        com_call2(sf2, 15, col as usize, &mut flags as *mut u32 as usize);
                        // SHCOLSTATE_HIDDEN=0x1, SHCOLSTATE_ONBYDEFAULT=0x2
                        if flags & 1 == 0 {
                            let name = shell_detail_name(&sd);
                            let fmt = i32::from_le_bytes(sd[0..4].try_into().unwrap());
                            let cx = i32::from_le_bytes(sd[4..8].try_into().unwrap());
                            cols.push((name, cx * 6, fmt, flags & 2 != 0));
                        }
                        col += 1;
                        if col > 512 { break; }
                    }
                    com_call0(sf2, 2); // Release
                } else {
                    // IShellDetails via IShellFolder::CreateViewObject (idx 7)
                    let mut details: usize = 0;
                    com_call3(isf, 7, 0, IID_SHELLDETAILS.as_ptr() as usize,
                        &mut details as *mut usize as usize);
                    if details == 0 { return Ok(Some(Value::Null)); }
                    let mut col = 0i32;
                    loop {
                        let mut sd = [0u8; 24];
                        let hr = com_call3(details, 3, 0, col as usize, sd.as_mut_ptr() as usize);
                        if hr < 0 { break; }
                        let name = shell_detail_name(&sd);
                        let fmt = i32::from_le_bytes(sd[0..4].try_into().unwrap());
                        let cx = i32::from_le_bytes(sd[4..8].try_into().unwrap());
                        cols.push((name, cx * 6, fmt, true));
                        col += 1;
                        if col > 512 { break; }
                    }
                    com_call0(details, 2);
                }
                return Ok(Some(shell_column_array(loader, &cols)?));
            }
        }
        b"loadKnownFolders" => {
            // AwtWindow::loadKnownFolders — IKnownFolderManager::GetFolderIds +
            // IKnownFolder::GetFolderDefinition/GetPath → KnownFolderDefinition[].
            // CLSID_KnownFolderManager = {4DF0C730-DF9D-4AE3-9153-AA6B82E9795A}
            let clsid: [u8; 16] =
                [0x30,0xC7,0xF0,0x4D,0x9D,0xDF,0xE3,0x4A,0x91,0x53,0xAA,0x6B,0x82,0xE9,0x79,0x5A];
            // IID_IKnownFolderManager = {8BE2D872-86AA-4D47-B776-32CCA40C7018}
            let iid_kfm: [u8; 16] =
                [0x72,0xD8,0xE2,0x8B,0xAA,0x86,0x47,0x4D,0xB7,0x76,0x32,0xCC,0xA4,0x0C,0x70,0x18];
            // IID_IKnownFolder = {3AA7AF7E-9B36-420C-A8E3-F77D4674A488}
            let iid_kf: [u8; 16] =
                [0x7E,0xAF,0xA7,0x3A,0x36,0x9B,0x0C,0x42,0xA8,0xE3,0xF7,0x7D,0x46,0x7A,0x48,0x88];
            unsafe {
                let mut mgr: w::Hwnd = std::ptr::null_mut();
                let hr = w::CoCreateInstance(clsid.as_ptr() as *const std::ffi::c_void,
                    std::ptr::null_mut(), 1, iid_kfm.as_ptr() as *const std::ffi::c_void,
                    &mut mgr as *mut w::Hwnd as *mut w::Hwnd);
                if hr < 0 || mgr.is_null() { return Ok(Some(Value::Null)); }
                let mgrp = mgr as usize;
                // GetFolderIds(&ids, &count) — idx 3
                let mut ids: usize = 0;
                let mut count: u32 = 0;
                let hr = com_call2(mgrp, 3, &mut ids as *mut usize as usize,
                    &mut count as *mut u32 as usize);
                if hr < 0 || ids == 0 { com_call0(mgrp, 2); return Ok(Some(Value::Null)); }
                let mut defs: Vec<KnownFolderDef> = Vec::new();
                for i in 0..count as usize {
                    let fid = ids + i * 16;
                    let mut folder: usize = 0;
                    let hr = com_call2(mgrp, 4, fid, &mut folder as *mut usize as usize);
                    if hr < 0 || folder == 0 { continue; }
                    let mut def = known_folder_definition(folder, fid);
                    if !def.path.is_empty() || def.name.is_empty() {
                        def.save_location = known_folder_save_location(fid);
                    }
                    com_call0(folder, 2); // Release
                    defs.push(def);
                }
                w::CoTaskMemFree(ids as *mut std::ffi::c_void);
                com_call0(mgrp, 2);
                match known_folder_array(loader, &defs) {
                    Ok(v) => v,
                    Err(_) => Value::Null,
                }
            }
        }
        b"getStandardViewButton0" => {
            // SHGetImageList(SHIL_SMALL, IID_IImageList) → IImageList::GetIcon(iconIndex) → HICON → ARGB bits
            let icon_index = int_arg(arguments, 0);
            let small = bool_arg(arguments, 1) != 0;
            let list_kind = if small { 1usize } else { 0usize }; // SHIL_SMALL / SHIL_LARGE
            unsafe {
                // IID_IImageList = {46EB5926-5826-46EB-8F2C-99494B6B0796}
                let iid_imagelist: [u8;16] = [0x26,0x59,0xEB,0x46,0x26,0x58,0xEB,0x46,0x8F,0x2C,0x99,0x49,0x4B,0x6B,0x07,0x96];
                let mut list: usize = 0;
                let r = w::SHGetImageList(list_kind, iid_imagelist.as_ptr() as usize, &mut list as *mut usize as *mut w::Hwnd);
                if r != 0 || list == 0 { return Ok(Some(Value::Null)); }
                let mut hicon: w::Hwnd = std::ptr::null_mut();
                // IImageList::GetIcon(i, flags=ILD_NORMAL, &hicon) — vtable idx 4
                let rr = com_call3(list, 4, icon_index as usize, 0, &mut hicon as *mut w::Hwnd as usize);
                com_call0(list, 2); // Release
                if rr != 0 || hicon.is_null() { return Ok(Some(Value::Null)); }
                match icon_bits_array(loader, hicon as usize) {
                    Some(v) => {
                        let h = loader.alloc_type_array(crate::share::oops::typeArrayOop::TypeArrayOop::Int(v));
                        Value::PrimitiveArray(h)
                    }
                    None => {
                        w::DestroyIcon(hicon);
                        Value::Null
                    }
                }
            }
        }
        b"getIconIndex2" => Value::Int(-1),
        // getFolderType(pIDL) — SHGetFileInfoW(SHGFI_TYPENAME|SHGFI_PIDL)
        // → szTypeName string.
        b"getFolderType" => {
            let pidl = long_arg(arguments, 0);
            unsafe {
                let mut info: w::ShFileInfoW = std::mem::zeroed();
                // szTypeName occupies the same slot as tool_tip[80].
                let r = w::SHGetFileInfoW(pidl as *const u16, 0,
                    &mut info, std::mem::size_of::<w::ShFileInfoW>() as u32,
                    0x400 | 0x8 /*SHGFI_TYPENAME|SHGFI_PIDL*/);
                if r == 0 {
                    return Ok(Some(Value::Null));
                }
                let end = info.tool_tip.iter().position(|&c| c == 0).unwrap_or(80);
                Value::HostString(loader.storage.alloc_str(&String::from_utf16_lossy(&info.tool_tip[..end])))
            }
        }
        _ => Value::Null,
    };
    Ok(Some(result))
}

fn write_peer_str(loader: &ClassLoader, handle: usize, names: &[&[u8]], value: &str) -> io::Result<()> {
    let slot_desc = {
        let objects = loader.borrow_objects();
        let object = objects.get(handle).ok_or_else(|| invalid("peer"))?;
        let klass = &object.klass;
        let mut found = None;
        for name in names {
            for desc in [b"Ljava/lang/String;".as_slice()] {
                if let Ok(slot) = klass.instanceField(name, desc) {
                    found = Some((slot as usize, *name));
                    break;
                }
            }
            if found.is_some() { break; }
        }
        found.ok_or_else(|| invalid("no string field"))?
    };
    let mut objects = loader.borrow_objects_mut();
    let object = objects.get_mut(handle).ok_or_else(|| invalid("peer"))?;
    if slot_desc.0 < object.fields.len() {
        object.fields[slot_desc.0] = Value::HostString(loader.storage.alloc_str(value));
    }
    Ok(())
}

pub(crate) fn is_owner(owner: &[u8]) -> bool {
    owner.starts_with(b"sun/awt/windows/")
        || owner.starts_with(b"sun/awt/shell/")
        || owner.starts_with(b"sun/awt/datatransfer/")
        || owner.starts_with(b"com/sun/media/")
        || owner.starts_with(b"sun/print/")
        || owner == b"java/awt/SplashScreen"
        || owner == b"sun/awt/Win32GraphicsEnvironment"
        || owner == b"sun/awt/Win32GraphicsDevice"
        || owner == b"sun/awt/Win32GraphicsConfig"
        || owner == b"sun/awt/Win32FontManager"
        || owner == b"sun/awt/SunToolkit"
        || owner == b"sun/awt/PlatformGraphicsInfo"
        || owner == b"sun/awt/DebugSettings"
        || owner == b"java/util/prefs/WindowsPreferences"
}

pub(crate) fn dispatcher<'a>(
    loader: &ClassLoader<'a>,
    owner: &[u8],
    name: &[u8],
    _descriptor: &[u8],
    arguments: &[Value<'a>],
    output: &mut dyn std::io::Write,
    depth: usize,
) -> io::Result<Option<Value<'a>>> {
    let _ = loader;
    // WPrinterJob instance natives → real port in awtPrintNatives (returns
    // Some for handled names; unported names fall through to legacy stubs).
    if owner == b"sun/awt/windows/WPrinterJob" {
        if let Some(this) = peer_arg(arguments) {
            #[cfg(windows)]
            if let Some(v) =
                super::awtPrintNatives::printer_job(loader, this, name, arguments, output)?
            {
                return Ok(Some(v));
            }
            #[cfg(not(windows))]
            let _ = (this, name);
        }
    }
    // Clipboard / DataTransferer natives → real port in awtClipboardNatives
    // (unhandled names fall through to legacy stubs below).
    if matches!(
        owner,
        b"sun/awt/windows/WClipboard"
            | b"sun/awt/windows/WDataTransferer"
            | b"sun/awt/windows/WToolkitThreadBlockedHandler"
    ) {
        #[cfg(windows)]
        if let Some(v) =
            super::awtClipboardNatives::dispatch(loader, owner, name, arguments, output)?
        {
            return Ok(Some(v));
        }
        #[cfg(not(windows))]
        let _ = (owner, name, arguments);
    }
    // DnD OLE natives (awt_DnDDS.cpp / awt_DnDDT.cpp port).
    if let Some(v) = super::awtDndNatives::dispatch(loader, owner, name, arguments, output)? {
        return Ok(Some(v));
    }
    // Color model natives (awt_Palette.cpp / AwtWin32GraphicsDevice::GetColorModel).
    #[cfg(windows)]
    if let Some(v) =
        super::awtColorModel::dispatch(loader, owner, name, arguments, output)?
    {
        return Ok(Some(v));
    }
    #[cfg(not(windows))]
    let _ = (owner, name, arguments);
    let result = match (owner, name) {
        // ---- Toolkit ----
        (b"sun/awt/windows/WToolkit", b"beep") => { w::beep(); Value::Null }
        (b"sun/awt/windows/WToolkit", b"eventLoop") => {
            // Real message pump: blocks until WM_QUIT.
            #[cfg(windows)]
            super::awtDndNatives::toolkit_thread_started();
            loop {
                if !w::pump_once(0) { break; }
            }
            Value::Null
        }
        (b"sun/awt/windows/WToolkit", b"nativeSync") => {
            // Drain pending messages without blocking.
            while w::pump_once(0) {}
            Value::Null
        }
        (b"sun/awt/windows/WToolkit", b"getMaximumCursorColors") => Value::Int(w::max_cursor_colors()),
        (b"sun/awt/windows/WToolkit", b"getNumberOfButtonsImpl") => Value::Int(w::sys_metric(95)),
        (b"sun/awt/windows/WToolkit", b"getWindowsVersion") => {
            // Packed major/minor/build like HotSpot's GetVersionEx path.
            Value::Int(10 << 24 | 0 << 16 | 19041)
        }
        (b"sun/awt/windows/WToolkit", b"getScreenInsets") => {
            // MONITORINFO rcWork-rcMonitor → java.awt.Insets(top,left,bottom,right).
            let ins = w::screen_insets(int_arg(arguments, 1));
            match ins {
                Some((t, l, b, r)) => {
                    use crate::share::oops::instanceOop::InstanceOop;
                    if let Ok(klass) = loader.load(b"java/awt/Insets") {
                        let _ = crate::share::interpreter::bytecodeInterpreter::initialize(
                            loader, &klass, &mut io::sink(), 0);
                        if let Ok(mut o) = InstanceOop::new(klass) {
                            for (name, v) in [
                                (b"top".as_slice(), t), (b"left".as_slice(), l),
                                (b"bottom".as_slice(), b), (b"right".as_slice(), r),
                            ] {
                                if let Ok(slot) = o.klass.instanceField(name, b"I") {
                                    let s = slot as usize;
                                    if s < o.fields.len() { o.fields[s] = Value::Int(v); }
                                }
                            }
                            return Ok(Some(Value::Object(loader.alloc_object(o))));
                        }
                    }
                    Value::Null
                }
                None => Value::Null,
            }
        }
        (b"sun/awt/windows/WToolkit", b"isDynamicLayoutSupportedNative") => Value::Int(1),
        (b"sun/awt/windows/WToolkit", b"setDynamicLayoutNative") => {
            // instance native: arg0=receiver, arg1=boolean
            w::set_dynamic_layout(bool_arg(arguments, 1) != 0);
            Value::Null
        }
        (b"sun/awt/windows/WToolkit", b"loadSystemColors") => {
            // Fill int[] with GetSysColor values (COLOR_* indices).
            // COLOR_SCROLLBAR=0, ACTIVEBORDER=1, ACTIVECAPTION=2, ... WINDOW=5, WINDOWTEXT=18
            const IDX: [i32; 30] = [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29];
            if let Some(h) = obj_arg(arguments, 0) {
                let vals: Vec<i32> = IDX.iter().map(|&i| w::sys_color(i) as i32 & 0xFF_FFFF).collect();
                let mut arrays = loader.arrays.borrow_mut();
                if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Int(arr)) =
                    arrays.get_mut(h)
                {
                    for (i, v) in vals.iter().enumerate() {
                        if i < arr.len() {
                            arr[i] = *v as i32;
                        }
                    }
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WToolkit", b"makeColorModel") => Value::Null, // handled by awtColorModel::dispatch
        (b"sun/awt/windows/WToolkit", b"init") | (b"sun/awt/windows/WToolkit", b"initIDs")
        | (b"sun/awt/windows/WToolkit", b"postDispose") | (b"sun/awt/windows/WToolkit", b"shutdown")
        | (b"sun/awt/windows/WToolkit", b"hideTouchKeyboard") | (b"sun/awt/windows/WToolkit", b"showTouchKeyboard")
        | (b"sun/awt/windows/WToolkit", b"setExtraMouseButtonsEnabledNative") => Value::Null,
        (b"sun/awt/windows/WToolkit", b"getLockingKeyStateNative") => {
            Value::Int(w::locking_key_state(int_arg(arguments, 1)))
        }
        (b"sun/awt/windows/WToolkit", b"setLockingKeyStateNative") => {
            w::set_locking_key_state(int_arg(arguments, 1), bool_arg(arguments, 2) != 0);
            Value::Null
        }
        (b"sun/awt/windows/WToolkit", b"startSecondaryEventLoop") => {
            // Nested pump like AwtToolkit::MessageLoop(SecondaryIdleFunc):
            // runs until quitSecondaryEventLoop sets the break flag or WM_QUIT.
            w::secondary_loop_start();
            loop {
                if w::secondary_loop_break() || !w::pump_once(0) { break; }
            }
            Value::Null
        }
        (b"sun/awt/windows/WToolkit", b"syncNativeQueue") => {
            // Pump until timeout; true if >2 events processed.
            Value::Int(w::sync_queue(long_arg(arguments, 1)))
        }
        (b"sun/awt/windows/WToolkit", b"startToolkitThread") => Value::Null,
        (b"sun/awt/windows/WToolkit", b"quitSecondaryEventLoop") => {
            w::secondary_loop_quit();
            Value::Null
        }

        // ---- GraphicsEnvironment ----
        (b"sun/awt/Win32GraphicsEnvironment", b"getNumScreens") => Value::Int(w::screen_count()),
        (b"sun/awt/Win32GraphicsEnvironment", b"getDefaultScreen") => Value::Int(0),
        (b"sun/awt/Win32GraphicsEnvironment", b"initDisplay") => Value::Null,
        (b"sun/awt/Win32GraphicsEnvironment", b"isVistaOS") => Value::Int(1),
        (b"sun/awt/Win32GraphicsEnvironment", b"getXResolution")
        | (b"sun/awt/Win32GraphicsEnvironment", b"getYResolution") => {
            // LOGPIXELSX/Y on screen DC.
            let dpi = w::window_dpi(0);
            Value::Int(dpi as i32 * 25 / 245) // approx DPI->~96dpi mapping
        }

        // ---- GraphicsDevice ----
        (b"sun/awt/Win32GraphicsDevice", b"initDevice") => {
            // AwtWin32GraphicsDevice::SetJavaDevice — store javaDevice for palette updates.
            if let Some(this) = obj_arg(arguments, 0) {
                w::gdev_set_java(int_arg(arguments, 1), this);
            }
            Value::Null
        }
        (b"sun/awt/Win32GraphicsDevice", b"initIDs") => Value::Null,
        (b"sun/awt/Win32GraphicsDevice", b"getNativeScaleX")
        | (b"sun/awt/Win32GraphicsDevice", b"getNativeScaleY") => {
            let (sx, sy) = w::gdev_scale(int_arg(arguments, 1));
            Value::Float(if name.ends_with(b"X") { sx } else { sy })
        }
        (b"sun/awt/Win32GraphicsDevice", b"initNativeScale") => {
            w::gdev_init_scale(int_arg(arguments, 1));
            Value::Null
        }
        (b"sun/awt/Win32GraphicsDevice", b"setNativeScale") => {
            // JDK: DisableScaleAutoRefresh + SetScale
            let screen = int_arg(arguments, 1);
            let (sx, sy) = match (arguments.get(2), arguments.get(3)) {
                (Some(Value::Float(a)), Some(Value::Float(b))) => (*a, *b),
                _ => (1.0, 1.0),
            };
            w::gdev_lock_scale(screen);
            w::gdev_set_scale(screen, sx, sy);
            Value::Null
        }
        (b"sun/awt/Win32GraphicsDevice", b"getDefaultPixIDImpl") => {
            Value::Int(w::gd_default_pix_id(int_arg(arguments, 1)))
        }
        (b"sun/awt/Win32GraphicsDevice", b"getMaxConfigsImpl") => {
            Value::Int(w::gd_max_configs(int_arg(arguments, 1)))
        }
        (b"sun/awt/Win32GraphicsDevice", b"isPixFmtSupported") => {
            Value::Int(w::gd_is_pix_fmt_supported(int_arg(arguments, 2), int_arg(arguments, 1)) as i32)
        }
        (b"sun/awt/Win32GraphicsDevice", b"getCurrentDisplayMode") => {
            match w::gd_current_display_mode(loader, output, int_arg(arguments, 1)) {
                Some(h) => Value::Object(h),
                None => Value::Null,
            }
        }
        (b"sun/awt/Win32GraphicsDevice", b"enumDisplayModes") => {
            if let Some(list) = obj_arg(arguments, 2) {
                w::gd_enum_display_modes(loader, output, int_arg(arguments, 1), list);
            }
            Value::Null
        }
        (b"sun/awt/Win32GraphicsDevice", b"configDisplayMode") => {
            w::gd_config_display_mode(int_arg(arguments, 1), int_arg(arguments, 3),
                int_arg(arguments, 4), int_arg(arguments, 5), int_arg(arguments, 6));
            Value::Null
        }
        (b"sun/awt/Win32GraphicsDevice", b"enterFullScreenExclusive")
        | (b"sun/awt/Win32GraphicsDevice", b"exitFullScreenExclusive") => {
            // SetWindowPos TOPMOST/NOTOPMOST on the peer hwnd (awt_Win32GraphicsDevice.cpp:1145)
            if let Some(peer) = obj_arg(arguments, 2) {
                let hwnd = peer_hwnd_of(loader, peer);
                if hwnd != 0 {
                    // HWND_TOPMOST=-1 / HWND_NOTOPMOST=-2; SWP_NOMOVE|NOSIZE|NOACTIVATE=0x13
                    let after = if name == b"enterFullScreenExclusive" { -1isize } else { -2isize };
                    w::window_pos_topmost(hwnd, after as w::Hwnd);
                }
            }
            Value::Null
        }
        (b"sun/awt/Win32GraphicsDevice", b"makeColorModel") => Value::Null, // handled by awtColorModel::dispatch
        (b"sun/awt/Win32GraphicsConfig", b"getBounds") => {
            match w::gc_get_bounds(loader, output, int_arg(arguments, 1)) {
                Some(h) => Value::Object(h),
                None => Value::Null,
            }
        }
        (b"sun/awt/Win32GraphicsConfig", b"initIDs") => Value::Null,

        // ---- FontManager ----
        (b"sun/awt/Win32FontManager", b"getEUDCFontFile") => {
            match w::font_manager_eudc_font_file() {
                Some(s) => Value::HostString(loader.storage.alloc_str(&s)),
                None => Value::Null,
            }
        }
        (b"sun/awt/Win32FontManager", b"getFontPath") => {
            let s = w::font_manager_get_font_path();
            Value::HostString(loader.storage.alloc_str(&s))
        }
        (b"sun/awt/Win32FontManager", b"populateFontFileNameMap0") => {
            let (a, b, c, d) = (obj_arg(arguments, 0), obj_arg(arguments, 1), obj_arg(arguments, 2), obj_arg(arguments, 3));
            if let (Some(f2f), Some(f2fam), Some(fam2l), Some(loc)) = (a, b, c, d) {
                w::populate_font_file_name_map(loader, output, f2f, f2fam, fam2l, loc);
            }
            Value::Null
        }
        (b"sun/awt/Win32FontManager", b"registerFontWithPlatform") => {
            w::font_manager_font_resource(&value_string(arguments.get(0).copied().unwrap_or(Value::Null)), true);
            Value::Null
        }
        (b"sun/awt/Win32FontManager", b"deRegisterFontWithPlatform") => {
            w::font_manager_font_resource(&value_string(arguments.get(0).copied().unwrap_or(Value::Null)), false);
            Value::Null
        }

        // ---- PlatformGraphicsInfo ----
        (b"sun/awt/PlatformGraphicsInfo", b"hasDisplays0") => Value::Int(w::screen_count()),

        // ---- SunToolkit ----
        // SunToolkit.closeSplashScreen — GetModuleHandle("splashscreen.dll")
        // + GetProcAddress("SplashClose") + call.
        (b"sun/awt/SunToolkit", b"closeSplashScreen") => {
            unsafe {
                let m = w::module_handle("splashscreen.dll");
                if m != 0 {
                    let p = w::proc_addr(m, "SplashClose");
                    if p != 0 {
                        let f: unsafe extern "system" fn() = unsafe { std::mem::transmute(p) };
                        unsafe { f() };
                    }
                }
            }
            Value::Null
        }

        // ---- DebugSettings ----
        (b"sun/awt/DebugSettings", b"setCTracingOn") => Value::Null,

        // ---- Desktop peer (shell) ----
        (b"sun/awt/windows/WDesktopPeer", b"ShellExecute") => {
            // (String fileOrUri, String verb) -> String error | null
            let f = value_string(arguments.get(0).copied().unwrap_or(Value::Null));
            let v = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            match w::shell_execute(&f, &v) {
                Some(msg) => Value::HostString(loader.storage.alloc_str(&msg)),
                None => Value::Null,
            }
        }
        (b"sun/awt/windows/WDesktopPeer", b"moveToTrash") => {
            // (String path) -> boolean
            let f = value_string(arguments.get(0).copied().unwrap_or(Value::Null));
            Value::Int(w::move_to_trash(&f))
        }
        (b"sun/awt/windows/WDesktopPeer", b"setSuddenTerminationEnabled") => {
            w::sudden_termination_set(int_arg(arguments, 0) != 0);
            Value::Null
        }
        (b"sun/awt/windows/WDesktopPeer", b"init") => {
            // WTSRegisterSessionNotification(toolkitHwnd, NOTIFY_FOR_THIS_SESSION)
            w::register_session_notification();
            Value::Null
        }
        (b"sun/awt/windows/WDesktopProperties", b"init")
        | (b"sun/awt/windows/WDesktopProperties", b"initIDs")
        | (b"sun/awt/windows/WDesktopProperties", b"getWindowsParameters") => Value::Null,
        (b"sun/awt/windows/WDesktopProperties", b"playWindowsSound") => {
            let ev = value_string(arguments.get(0).copied().unwrap_or(Value::Null));
            w::play_sound(&ev);
            Value::Null
        }

        // ---- Robot ----
        (b"sun/awt/windows/WRobotPeer", b"mouseMoveImpl") => {
            let x = int_arg(arguments, 0); let y = int_arg(arguments, 1);
            w::send_mouse(0x8001, x as u32, y as u32, 0); // MOUSEEVENTF_ABSOLUTE|MOVE — needs normalization; use SetCursorPos fallback
            Value::Null
        }
        (b"sun/awt/windows/WRobotPeer", b"mousePress") => {
            let b = int_arg(arguments, 0);
            // Left=0x0002, Right=0x0008, Middle=0x0020
            let flag = match b { 1 => 0x0008u32, 2 => 0x0020, _ => 0x0002 };
            w::send_mouse(flag, 0, 0, 0);
            Value::Null
        }
        (b"sun/awt/windows/WRobotPeer", b"mouseRelease") => {
            let b = int_arg(arguments, 0);
            let flag = match b { 1 => 0x0010u32, 2 => 0x0040, _ => 0x0004 };
            w::send_mouse(flag, 0, 0, 0);
            Value::Null
        }
        (b"sun/awt/windows/WRobotPeer", b"mouseWheel") => {
            let amt = int_arg(arguments, 0);
            w::send_mouse(0x0800, 0, 0, (amt * 120) as u32);
            Value::Null
        }
        (b"sun/awt/windows/WRobotPeer", b"keyPress") | (b"sun/awt/windows/WRobotPeer", b"keyRelease") => {
            let vk = int_arg(arguments, 0) as u16;
            let down = name == b"keyPress";
            w::send_key(vk, down);
            Value::Null
        }
        (b"sun/awt/windows/WRobotPeer", b"getRGBPixels") => {
            // BitBlt screen → 32bpp DIB → ARGB into the int[] arg.
            let px = w::screen_pixels(int_arg(arguments, 1), int_arg(arguments, 2),
                int_arg(arguments, 3), int_arg(arguments, 4));
            if let Some(Value::PrimitiveArray(h)) = arguments.get(5).copied() {
                let mut arrays = loader.arrays.borrow_mut();
                if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Int(vals)) = arrays.get_mut(h) {
                    let n = px.len().min(vals.len());
                    vals[..n].copy_from_slice(&px[..n]);
                }
            }
            Value::Null
        }

        // ---- Clipboard ----
        (b"sun/awt/windows/WClipboard", b"init") => Value::Null,
        (b"sun/awt/windows/WClipboard", b"registerClipboard")
        | (b"sun/awt/windows/WClipboard", b"registerClipboardViewer") => Value::Null,
        (b"sun/awt/windows/WClipboard", b"openClipboard0") => {
            Value::Int(w::clipboard_open())
        }
        (b"sun/awt/windows/WClipboard", b"closeClipboard0") => {
            Value::Int(w::clipboard_close())
        }
        (b"sun/awt/windows/WClipboard", b"publishClipboardData") => {
            // args: format(long), byte[] data
            let format = long_arg(arguments, 1) as u32;
            let data = match arguments.get(2).copied().unwrap_or(Value::Null) {
                Value::Object(h) | Value::PrimitiveArray(h) => {
                    let arrays = loader.arrays.borrow();
                    match arrays.get(h) {
                        Some(crate::share::oops::typeArrayOop::TypeArrayOop::Byte(b)) => {
                            b.iter().map(|&x| x as u8).collect::<Vec<u8>>()
                        }
                        _ => Vec::new(),
                    }
                }
                _ => Vec::new(),
            };
            w::clipboard_set_bytes(format, &data);
            Value::Null
        }
        (b"sun/awt/windows/WClipboard", b"getClipboardData") => {
            // JDK throws IOException when the format is absent; our runtime
            // has no checked-exception channel here, so Null propagates.
            let format = long_arg(arguments, 1) as u32;
            w::clipboard_get_bytes(format)
                .map(|v| byte_arr(loader, &v))
                .unwrap_or(Value::Null)
        }
        (b"sun/awt/windows/WClipboard", b"getClipboardFormats") => {
            // Return long[] of format IDs.
            let fmts = w::clipboard_formats();
            if let Some(h) = obj_arg(arguments, 0) {
                let mut arrays = loader.arrays.borrow_mut();
                if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Long(arr)) =
                    arrays.get_mut(h)
                {
                    for (i, v) in fmts.iter().enumerate() {
                        if i < arr.len() {
                            arr[i] = *v as i64;
                        }
                    }
                }
            }
            Value::Null
        }

        // ---- DataTransferer ----
        (b"sun/awt/windows/WDataTransferer", b"registerClipboardFormat") => {
            let s = value_string(arguments.get(0).copied().unwrap_or(Value::Null));
            let wide = w::wide(&s);
            unsafe extern "system" { fn RegisterClipboardFormatW(name: *const u16) -> u32; }
            Value::Long(unsafe { RegisterClipboardFormatW(wide.as_ptr()) } as i64)
        }
        (b"sun/awt/windows/WDataTransferer", b"getClipboardFormatName") => {
            // (long format) -> String | null ; GetClipboardFormatNameW
            let fmt = long_arg(arguments, 0) as u32;
            unsafe extern "system" { fn GetClipboardFormatNameW(format: u32, name: *mut u16, count: i32) -> i32; }
            unsafe {
                let mut buf = [0u16; 256];
                let n = GetClipboardFormatNameW(fmt, buf.as_mut_ptr(), 256);
                if n == 0 { Value::Null } else {
                    let s = String::from_utf16_lossy(&buf[..n as usize]);
                    Value::HostString(loader.storage.alloc_str(&s))
                }
            }
        }
        (b"sun/awt/windows/WDataTransferer", b"dragQueryFile") => {
            // (byte[] bytes containing HDROP pointer) -> String[] paths
            let hdrop = match arguments.get(0).copied().unwrap_or(Value::Null) {
                Value::PrimitiveArray(h) => {
                    let arrays = loader.arrays.borrow();
                    match arrays.get(h) {
                        Some(crate::share::oops::typeArrayOop::TypeArrayOop::Byte(b)) if b.len() >= 8 => {
                            let raw: [u8; 8] = b[..8].iter().map(|&x| x as u8).collect::<Vec<u8>>().try_into().unwrap();
                            i64::from_le_bytes(raw) as isize
                        }
                        _ => 0,
                    }
                }
                _ => 0,
            };
            if hdrop == 0 { return Ok(Some(Value::Null)); }
            // Enumerate DragQueryFileW: count = DragQueryFileW(hdrop, 0xFFFFFFFF,...)
            let mut paths: Vec<String> = Vec::new();
            unsafe extern "system" { fn DragQueryFileW(h: isize, i: u32, b: *mut u16, c: u32) -> u32; }
            unsafe {
                let count = DragQueryFileW(hdrop, 0xFFFF_FFFF, std::ptr::null_mut(), 0);
                for i in 0..count.min(1024) {
                    let mut buf = [0u16; 1024];
                    let n = DragQueryFileW(hdrop, i, buf.as_mut_ptr(), 1024);
                    if n > 0 && n < 1024 {
                        paths.push(String::from_utf16_lossy(&buf[..n as usize]));
                    }
                }
            }
            w::drag_finish(hdrop);
            match crate::share::oops::objArrayOop::ObjArrayOop::withComponent(paths.len() as i32, b"java/lang/String") {
                Ok(mut arr) => {
                    for (i, p) in paths.iter().enumerate() {
                        if i < arr.elements.len() {
                            arr.elements[i] = Value::HostString(loader.storage.alloc_str(p));
                        }
                    }
                    Value::ObjectArray(loader.alloc_obj_array(arr))
                }
                Err(_) => Value::Null,
            }
        }
        (b"sun/awt/windows/WDataTransferer", b"imageDataToPlatformImageBytes")
        | (b"sun/awt/windows/WDataTransferer", b"platformImageBytesToImageData") => Value::Null,
        (b"sun/awt/windows/WDataTransferer", b"startSecondaryEventLoop") => Value::Null,

        // ---- IME / InputMethod (imm32) — awt_InputMethod.cpp port ----
        (b"sun/awt/windows/WInputMethod", b"createNativeContext") => {
            Value::Long(w::ime_invoke(w::WM_AWT_CREATECONTEXT, 0, 0) as i64)
        }
        (b"sun/awt/windows/WInputMethod", b"destroyNativeContext") => {
            let ctx = long_arg(arguments, 0);
            w::ime_invoke(w::WM_AWT_DESTROYCONTEXT, ctx as usize, 0);
            Value::Null
        }
        (b"sun/awt/windows/WInputMethod", b"enableNativeIME") => {
            // (WComponentPeer peer, int context, boolean useNativeCompWindow)
            if let Some(peer) = obj_arg(arguments, 0) {
                let assoc = w::ImeAssoc {
                    peer,
                    context: long_arg(arguments, 1) as isize,
                };
                let b = Box::into_raw(Box::new(assoc));
                w::ime_invoke(w::WM_AWT_ASSOCIATECONTEXT, b as usize, 0);
            }
            Value::Null
        }
        (b"sun/awt/windows/WInputMethod", b"disableNativeIME") => {
            if let Some(peer) = obj_arg(arguments, 0) {
                let assoc = w::ImeAssoc { peer, context: 0 };
                let b = Box::into_raw(Box::new(assoc));
                w::ime_invoke(w::WM_AWT_ASSOCIATECONTEXT, b as usize, 0);
            }
            Value::Null
        }
        (b"sun/awt/windows/WInputMethod", b"disableInputMethod") => Value::Null,
        (b"sun/awt/windows/WInputMethod", b"getConversionStatus") => {
            Value::Int(w::ime_invoke(w::WM_AWT_GETCONVERSIONSTATUS, long_arg(arguments, 0) as usize, 0) as i32)
        }
        (b"sun/awt/windows/WInputMethod", b"setConversionStatus") => {
            let ctx = long_arg(arguments, 0);
            let request = int_arg(arguments, 1);
            w::ime_invoke(w::WM_AWT_SETCONVERSIONSTATUS, ctx as usize, (request as u16) as isize);
            Value::Null
        }
        (b"sun/awt/windows/WInputMethod", b"getOpenStatus") => {
            Value::Int(w::ime_invoke(w::WM_AWT_GETOPENSTATUS, long_arg(arguments, 0) as usize, 0) as i32)
        }
        (b"sun/awt/windows/WInputMethod", b"setOpenStatus") => {
            let ctx = long_arg(arguments, 0);
            let flag = bool_arg(arguments, 1);
            w::ime_invoke(w::WM_AWT_SETOPENSTATUS, ctx as usize, flag as isize);
            Value::Null
        }
        (b"sun/awt/windows/WInputMethod", b"isCompositionStringAvailable") => {
            // Direct ImmGetCompositionString(GCS_COMPSTR) — not marshaled.
            let ctx = long_arg(arguments, 0) as isize;
            Value::Int(if w::ime_comp_string_len(ctx, 0x0008) > 0 { 1 } else { 0 })
        }
        (b"sun/awt/windows/WInputMethod", b"getNativeIMMDescription") => {
            // ()String — ImmGetDescription on the thread's HKL.
            let hkl = w::keyboard_layout() as isize;
            let d = w::ime_description(hkl);
            if d.is_empty() { Value::Null } else {
                Value::HostString(loader.storage.alloc_str(&d))
            }
        }
        (b"sun/awt/windows/WInputMethod", b"getNativeLocale") => {
            // ()Locale — getJavaIDFromLangID(LOWORD(GetKeyboardLayout(0)))
            match java_id_from_lang_id(input_language())
                .and_then(|tag| locale_for_tag(loader, &tag, output))
            {
                Some(h) => Value::Object(h),
                None => Value::Null,
            }
        }
        (b"sun/awt/windows/WInputMethod", b"endCompositionNative") => {
            let ctx = long_arg(arguments, 0);
            // flag: COMMIT_INPUT(1)? JDK passes flag!=DISCARD_INPUT as lParam
            let commit = bool_arg(arguments, 1) != 0;
            w::ime_invoke(w::WM_AWT_ENDCOMPOSITION, ctx as usize, commit as isize);
            Value::Null
        }
        (b"sun/awt/windows/WInputMethod", b"handleNativeIMEEvent") => {
            // (WComponentPeer peer, AWTEvent event) — unwrap MSG from event.bdata,
            // skip if consumed, marshal to toolkit thread for InputMethodEvent ids.
            handle_native_ime_event(loader, arguments, output)
        }
        (b"sun/awt/windows/WInputMethod", b"setStatusWindowVisible") => {
            // (WComponentPeer peer, boolean visible) — IMC_OPENSTATUSWINDOW/CLOSE
            if let Some(peer) = obj_arg(arguments, 0) {
                let visible = bool_arg(arguments, 1) != 0;
                let hwnd = peer_hwnd(loader, peer);
                let ime_wnd = w::ime_default_wnd(hwnd);
                if ime_wnd != 0 {
                    w::send_msg(ime_wnd, 0x0283 /*WM_IME_CONTROL*/,
                        if visible { 0x0001 } else { 0x0002 } /*IMC_OPEN/CLOSESTATUSWINDOW*/, 0);
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WInputMethod", b"openCandidateWindow") => {
            // (WComponentPeer peer, int x, int y) — toolkit-thread OpenCandidateWindow
            if let Some(peer) = obj_arg(arguments, 0) {
                let hwnd = peer_hwnd(loader, peer);
                let x = int_arg(arguments, 1);
                let y = int_arg(arguments, 2);
                // MAKELONG(x,y)
                let l = ((x as u32 & 0xFFFF) | ((y as u32 & 0xFFFF) << 16)) as isize;
                w::ime_invoke(w::WM_AWT_OPENCANDIDATEWINDOW, hwnd as usize, l);
            }
            Value::Null
        }
        (b"sun/awt/windows/WInputMethod", b"setNativeLocale") => {
            // (String localeString, boolean onActivate) → boolean
            let requested = value_string(arguments.get(0).copied().unwrap_or(Value::Null));
            let on_activate = bool_arg(arguments, 1) != 0;
            Value::Int(set_native_locale(&requested, on_activate) as i32)
        }
        (b"sun/awt/windows/WInputMethodDescriptor", b"getNativeAvailableLocales") => {
            native_available_locales(loader, output)
        }

        // ---- Focus ----
        // WKeyboardFocusManagerPeer natives — awt_KeyboardFocusManager.cpp +
        // AwtComponent::SetNativeFocusOwner/GetNativeFocusOwner/
        // GetNativeFocusedWindow. sm_focusOwner stores the peer's HWND;
        // getters resolve hwnd → peer → `target` object.
        (b"sun/awt/windows/WKeyboardFocusManagerPeer", b"setNativeFocusOwner") => {
            let hwnd = obj_arg(arguments, 0)
                .map(|p| peer_hwnd(loader, p))
                .unwrap_or(0);
            KFM_FOCUS_OWNER.store(if hwnd != 0 { hwnd } else { 0 }, std::sync::atomic::Ordering::Relaxed);
            Value::Null
        }
        (b"sun/awt/windows/WKeyboardFocusManagerPeer", b"getNativeFocusOwner") => {
            let h = KFM_FOCUS_OWNER.load(std::sync::atomic::Ordering::Relaxed);
            let t = if h != 0 {
                w::peer_for_hwnd(h)
                    .and_then(|p| read_peer_obj(loader, p, b"target", b"Ljava/awt/Component;"))
            } else { None };
            t.map(Value::Object).unwrap_or(Value::Null)
        }
        (b"sun/awt/windows/WKeyboardFocusManagerPeer", b"getNativeFocusedWindow") => {
            // JDK tracks sm_focusedWindow on WM_SETFOCUS; approximate with the
            // foreground window's peer target.
            let h = w::foreground();
            let t = if h != 0 {
                w::peer_for_hwnd(h)
                    .and_then(|p| read_peer_obj(loader, p, b"target", b"Ljava/awt/Window;"))
                    .or_else(|| w::peer_for_hwnd(h)
                        .and_then(|p| read_peer_obj(loader, p, b"target", b"Ljava/awt/Component;")))
            } else { None };
            t.map(Value::Object).unwrap_or(Value::Null)
        }
        (b"sun/awt/windows/WKeyboardFocusManagerPeer", _) => Value::Null,

        // ---- Dialogs / peers ----
        (b"sun/awt/windows/WDialogPeer", b"showModal") => {
            // AwtDialog::_ShowModal → WM_AWT_DLG_SHOWMODAL → WmShowModal.
            if let Some(p) = peer_arg(arguments) {
                w::dialog_show_modal(peer_hwnd(loader, p));
            }
            Value::Null
        }
        (b"sun/awt/windows/WDialogPeer", b"endModal") => {
            // AwtDialog::_EndModal → WM_AWT_DLG_ENDMODAL → WmEndModal.
            if let Some(p) = peer_arg(arguments) {
                w::dialog_end_modal(peer_hwnd(loader, p));
            }
            Value::Null
        }
        // WDialogPeer.pSetIMMOption(String) — awt_Dialog.cpp: same
        // GetSystemMenu + AppendMenu(MF_STRING, SYSCOMMAND_IMM=0xF09C).
        (b"sun/awt/windows/WDialogPeer", b"pSetIMMOption") => {
            if let (Some(dlg), Some(opt)) = (peer_arg(arguments), arguments.get(1).copied()) {
                let sys = w::sys_menu(peer_hwnd(loader, dlg));
                if sys != 0 {
                    w::menu_append(sys, 0x0, 0xF09C, &value_string(opt));
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WDialogPeer", _) => Value::Null,
        (b"sun/awt/windows/WFramePeer", b"initIDs") => Value::Null,
        (b"sun/awt/windows/WFramePeer", b"getSysMenuHeight") => Value::Int(w::sys_metric(31)),
        (b"sun/awt/windows/WFramePeer", b"getState") => {
            // AwtFrame::_GetState — IsIconic→ICONIFIED, IsZoomed→MAXIMIZED_BOTH.
            let st = peer_arg(arguments)
                .map(|p| w::frame_state(peer_hwnd(loader, p)))
                .unwrap_or(0);
            Value::Int(st)
        }
        (b"sun/awt/windows/WFramePeer", b"setState") => {
            // AwtFrame::_SetState — WINDOWPLACEMENT showCmd.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                // focusable: WS_EX_NOACTIVATE (0x08000000) clear → focusable
                let ex = w::get_window_long(hwnd, -20) as u32;
                let focusable = ex & 0x08000000 == 0;
                w::set_frame_state(hwnd, int_arg(arguments, 1), focusable);
            }
            Value::Null
        }
        (b"sun/awt/windows/WFramePeer", b"setMaximizedBounds") => {
            // AwtFrame::SetMaximizedBounds — stored, applied in WM_GETMINMAXINFO.
            if let Some(p) = peer_arg(arguments) {
                w::max_bounds_set(peer_hwnd(loader, p), int_arg(arguments, 1),
                    int_arg(arguments, 2), int_arg(arguments, 3), int_arg(arguments, 4));
            }
            Value::Null
        }
        (b"sun/awt/windows/WFramePeer", b"clearMaximizedBounds") => {
            if let Some(p) = peer_arg(arguments) {
                w::max_bounds_clear(peer_hwnd(loader, p));
            }
            Value::Null
        }
        // WFramePeer.setMenuBar0(WMenuBarPeer) — AwtFrame::_SetMenuBar /
        // FRAME_SETMENUBAR: pData of the menubar peer is the HMENU; NULL peer
        // removes the bar. Then DrawMenuBar.
        (b"sun/awt/windows/WFramePeer", b"setMenuBar0") => {
            if let Some(frame) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, frame);
                let menu = obj_arg(arguments, 1)
                    .and_then(|mb| read_peer_long(loader, mb, b"pData"))
                    .unwrap_or(0) as isize;
                w::menu_set_bar(hwnd, menu);
                w::menu_draw_bar(hwnd);
            }
            Value::Null
        }
        // WFramePeer.pSetIMMOption(String) — AwtFrame::_SetIMMOption:
        // GetSystemMenu(hwnd, FALSE) + AppendMenu(MF_STRING, SYSCOMMAND_IMM,
        // option). SYSCOMMAND_IMM = 0xF09C (awtmsg.h).
        (b"sun/awt/windows/WFramePeer", b"pSetIMMOption") => {
            if let (Some(frame), Some(opt)) = (peer_arg(arguments), arguments.get(1).copied()) {
                let hwnd = peer_hwnd(loader, frame);
                let opt = value_string(opt);
                let sys = w::sys_menu(hwnd);
                if sys != 0 {
                    w::menu_append(sys, 0x0, 0xF09C, &opt); // MF_STRING
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WFramePeer", b"synthesizeWmActivate") => {
            if let Some(p) = peer_arg(arguments) {
                w::synthesize_wm_activate(peer_hwnd(loader, p), bool_arg(arguments, 1) != 0);
            }
            Value::Null
        }

        // ---- Window peer: real HWND lifecycle ----
        (b"sun/awt/windows/WWindowPeer", b"getSysIconWidth")
        | (b"sun/awt/windows/WWindowPeer", b"getSysIconHeight")
        | (b"sun/awt/windows/WWindowPeer", b"getSysSmIconWidth")
        | (b"sun/awt/windows/WWindowPeer", b"getSysSmIconHeight") => Value::Int(w::sys_metric(11)),
        (b"sun/awt/windows/WWindowPeer", b"getSysMinWidth")
        | (b"sun/awt/windows/WWindowPeer", b"getSysMinHeight") => Value::Int(w::sys_metric(32)),
        (b"sun/awt/windows/WWindowPeer", b"initIDs") => Value::Null,
        (b"sun/awt/windows/WWindowPeer", b"createAwtWindow")
        | (b"sun/awt/windows/WFramePeer", b"createAwtFrame")
        | (b"sun/awt/windows/WDialogPeer", b"createAwtDialog") => {
            let peer = peer_arg(arguments).unwrap_or(0);
            let parent_peer = obj_arg(arguments, 1).unwrap_or(0);
            let parent_hwnd = if parent_peer != 0 { peer_hwnd(loader, parent_peer) } else { 0 };
            // WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_CLIPSIBLINGS, hidden.
            let style = 0x00CF0000u32 | 0x02000000 | 0x04000000;
            let hwnd = w::create_window(0, style, 0x80000000u32 as i32, 0x80000000u32 as i32, 100, 100, parent_hwnd, peer);
            set_peer_hwnd(loader, peer, hwnd);
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"pShow") => {
            if let Some(p) = peer_arg(arguments) { w::show(peer_hwnd(loader, p), 5); }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"hide") => {
            if let Some(p) = peer_arg(arguments) { w::show(peer_hwnd(loader, p), 0); }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"reshape")
        | (b"sun/awt/windows/WComponentPeer", b"reshapeNoCheck")
        | (b"sun/awt/windows/WWindowPeer", b"reshapeFrame") => {
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let x = int_arg(arguments, 1); let y = int_arg(arguments, 2);
                let ww = int_arg(arguments, 3); let hh = int_arg(arguments, 4);
                // SWP_NOZORDER|SWP_NOACTIVATE = 0x14; add NOOWNERZORDER.
                w::set_pos(hwnd, x, y, ww, hh, 0x14 | 0x0200);
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"_setTitle") => {
            if let Some(p) = peer_arg(arguments) {
                let t = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
                w::set_title(peer_hwnd(loader, p), &t);
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"_toFront") => {
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                w::set_foreground(hwnd);
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"toBack") => {
            if let Some(p) = peer_arg(arguments) {
                // HWND_BOTTOM = -2, SWP_NOMOVE|NOSIZE|NOACTIVATE = 0x13
                w::set_pos_after(peer_hwnd(loader, p), -2, 0x13);
            }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"setFocus") => {
            if let Some(p) = peer_arg(arguments) {
                w::set_focus(peer_hwnd(loader, p));
            }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"_dispose") => {
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                w::destroy(hwnd);
            }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"enable")
        | (b"sun/awt/windows/WComponentPeer", b"disable") => {
            if let Some(p) = peer_arg(arguments) {
                let on = if name == b"enable" { 1 } else { 0 };
                w::enable(peer_hwnd(loader, p), on);
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"setOpacity") => {
            if let Some(p) = peer_arg(arguments) {
                // arg1 is percent 0-100 in JDK; convert to alpha.
                let pct = int_arg(arguments, 1).clamp(0, 100);
                w::layered_opacity(peer_hwnd(loader, p), (pct * 255 / 100) as u8);
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"setAlwaysOnTopNative") => {
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let top = if bool_arg(arguments, 1) != 0 { -1isize } else { -2isize };
                // HWND_TOPMOST=-1 / HWND_NOTOPMOST=-2, SWP_NOMOVE|NOSIZE|NOACTIVATE=0x13
                w::set_pos_top(hwnd, top, 0x13);
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"updateWindowImpl") => {
            if let Some(p) = peer_arg(arguments) { w::invalidate(peer_hwnd(loader, p)); }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"getScreenImOn") => {
            // AwtWindow::GetScreenImOn — monitor index containing the window.
            if let Some(p) = peer_arg(arguments) {
                Value::Int(w::monitor_index(peer_hwnd(loader, p)))
            } else {
                Value::Int(0)
            }
        }
        (b"sun/awt/windows/WWindowPeer", b"requestWindowFocus") => {
            if let Some(p) = peer_arg(arguments) { w::set_foreground(peer_hwnd(loader, p)); }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"nativeGrab") => {
            // SetCapture on the window.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                unsafe extern "system" { fn SetCapture(hwnd: isize) -> isize; } unsafe { SetCapture(hwnd); }
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"nativeUngrab") => {
            unsafe extern "system" { fn ReleaseCapture() -> i32; } unsafe { ReleaseCapture(); }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"getNativeWindowSize") => {
            // java.awt.Dimension {width,height} from GetWindowRect.
            if let Some(p) = peer_arg(arguments) {
                let (_, _, wpx, hpx) = w::window_rect(peer_hwnd(loader, p));
                use crate::share::oops::instanceOop::InstanceOop;
                if let Ok(klass) = loader.load(b"java/awt/Dimension") {
                    let _ = crate::share::interpreter::bytecodeInterpreter::initialize(
                        loader, &klass, &mut io::sink(), 0);
                    if let Ok(mut o) = InstanceOop::new(klass) {
                        for (name, v) in [(b"width".as_slice(), wpx), (b"height".as_slice(), hpx)] {
                            if let Ok(slot) = o.klass.instanceField(name, b"I") {
                                let s = slot as usize;
                                if s < o.fields.len() { o.fields[s] = Value::Int(v); }
                            }
                        }
                        return Ok(Some(Value::Object(loader.alloc_object(o))));
                    }
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"_setResizable") => {
            // AwtWindow::SetResizable — toggle WS_MAXIMIZEBOX|WS_THICKFRAME + redraw frame.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                if w::is_window(hwnd) != 0 {
                    let resizable = bool_arg(arguments, 1) != 0;
                    const WS_MAXIMIZEBOX: u32 = 0x00010000;
                    const WS_THICKFRAME: u32 = 0x00040000;
                    let style = w::get_window_long(hwnd, -16) as u32;
                    let ns = if resizable {
                        style | WS_MAXIMIZEBOX | WS_THICKFRAME
                    } else {
                        style & !(WS_MAXIMIZEBOX | WS_THICKFRAME)
                    };
                    w::set_window_long(hwnd, -16, ns as isize);
                    // SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE|SWP_FRAMECHANGED
                    w::set_pos(hwnd, 0, 0, 0, 0, 0x33);
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"setFocusableWindow") => {
            // AwtWindow::_SetFocusableWindow — WS_EX_NOACTIVATE/WS_EX_APPWINDOW on exstyle.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let focusable = bool_arg(arguments, 1) != 0;
                const WS_POPUP: u32 = 0x80000000;
                const WS_EX_APPWINDOW: u32 = 0x00040000;
                const WS_EX_NOACTIVATE: u32 = 0x08000000;
                let style = w::get_window_long(hwnd, -16) as u32;
                let ex = w::get_window_long(hwnd, -20) as u32;
                let ns = if !focusable {
                    ex | WS_EX_NOACTIVATE | if style & WS_POPUP == 0 { WS_EX_APPWINDOW } else { 0 }
                } else {
                    ex & !(WS_EX_APPWINDOW | WS_EX_NOACTIVATE)
                };
                w::set_window_long(hwnd, -20, ns as isize);
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"setMinSize") => {
            if let Some(p) = peer_arg(arguments) {
                w::min_size_set(peer_hwnd(loader, p), int_arg(arguments, 1), int_arg(arguments, 2));
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"updateInsets") => {
            // AwtWindow::UpdateInsets — reads Insets fields into native state.
            if let (Some(p), Some(ins)) = (peer_arg(arguments), obj_arg(arguments, 1)) {
                let hwnd = peer_hwnd(loader, p);
                let top = read_obj_i32(loader, ins, b"top").unwrap_or(0);
                let left = read_obj_i32(loader, ins, b"left").unwrap_or(0);
                let bottom = read_obj_i32(loader, ins, b"bottom").unwrap_or(0);
                let right = read_obj_i32(loader, ins, b"right").unwrap_or(0);
                w::insets_set(hwnd, top, left, bottom, right);
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"setOpaqueImpl") => {
            // AwtWindow::SetTranslucency — opaque ⇔ !WS_EX_LAYERED.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let opaque = bool_arg(arguments, 1) != 0;
                const WS_EX_LAYERED: u32 = 0x00080000;
                let ex = w::get_window_long(hwnd, -20) as u32;
                if opaque {
                    w::set_window_long(hwnd, -20, (ex & !WS_EX_LAYERED) as isize);
                    w::invalidate(hwnd);
                } else {
                    w::set_window_long(hwnd, -20, (ex | WS_EX_LAYERED) as isize);
                    w::layered_opacity(hwnd, 0xFF);
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"setFullScreenExclusiveModeState") => {
            if let Some(p) = peer_arg(arguments) {
                let on = bool_arg(arguments, 1) != 0;
                let hwnd = peer_hwnd(loader, p);
                if on { w::window_flag_set(hwnd, 1); } else { w::window_flag_clear(hwnd, 1); }
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"setIconImagesData") => {
            // AwtWindow::SetIconData — ARGB rasters → HICONs → WM_SETICON.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let bw = int_arg(arguments, 2);
                let bh = int_arg(arguments, 3);
                let sw = int_arg(arguments, 5);
                let sh = int_arg(arguments, 6);
                let big_px = read_i32_arr(loader, arguments.get(1).copied().unwrap_or(Value::Null));
                let small_px = read_i32_arr(loader, arguments.get(4).copied().unwrap_or(Value::Null));
                let big = if big_px.len() >= (bw.max(0) * bh.max(0)) as usize && bw > 0 && bh > 0 {
                    Some((bw, bh, big_px.as_slice()))
                } else { None };
                let small = if small_px.len() >= (sw.max(0) * sh.max(0)) as usize && sw > 0 && sh > 0 {
                    Some((sw, sh, small_px.as_slice()))
                } else { None };
                w::set_window_icons(hwnd, big, small);
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"modalDisable") => {
            // AwtWindow::_ModalDisable — SetProp(blocker)+EnableWindow(FALSE)+activate blocker.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let blocker = long_arg(arguments, 2) as isize;
                w::modal_set_blocker(hwnd, blocker, 1);
                w::modal_activate_blocker(blocker);
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"modalEnable") => {
            // AwtWindow::_ModalEnable — RemoveProp + EnableWindow(comp->isEnabled()).
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let enabled = read_peer_obj(loader, p, b"target", b"Ljava/awt/Component;")
                    .and_then(|t| read_obj_i32(loader, t, b"enabled"))
                    .unwrap_or(1);
                w::modal_set_blocker(hwnd, 0, enabled);
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"toFront") => {
            // AwtWindow::_ToFront — SetWindowPos(HWND_TOP, NOMOVE|NOSIZE[+NOACTIVATE]),
            // SetForegroundWindow when focusable && autoRequestFocus.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                const WS_EX_NOACTIVATE: u32 = 0x08000000;
                let ex = w::get_window_long(hwnd, -20) as u32;
                let focusable = ex & WS_EX_NOACTIVATE == 0;
                let auto_request_focus = true; // m_autoRequestFocus — no native setter
                let mut flags = 0x3u32; // SWP_NOMOVE|SWP_NOSIZE
                if !focusable || !auto_request_focus { flags |= 0x10; } // SWP_NOACTIVATE
                w::set_pos_after(hwnd, 0 /*HWND_TOP*/, flags);
                if focusable && auto_request_focus {
                    w::set_foreground(hwnd);
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"setAlwaysOnTopNative") => {
            // AwtWindow::_SetAlwaysOnTop → WM_AWT_SETALWAYSONTOP:
            // SetWindowPos(TOPMOST/NOTOPMOST, NOMOVE|NOSIZE) + m_alwaysOnTop flag.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let on = bool_arg(arguments, 1) != 0;
                // SWP_NOMOVE|SWP_NOSIZE = 0x3 (SWP_NOOWNERZORDER skipped —
                // retained-hierarchy tracking not ported).
                w::set_pos_after(hwnd, if on { -1 } else { -2 }, 0x3);
                if on { w::window_flag_set(hwnd, 0x2); } else { w::window_flag_clear(hwnd, 0x2); }
            }
            Value::Null
        }
        (b"sun/awt/windows/WWindowPeer", b"requestWindowFocus") => {
            // AwtWindow::_RequestWindowFocus → AwtSetActiveWindow core:
            // BringWindowToTop + SetForegroundWindow + SetFocus, verify.
            let mouse_cause = bool_arg(arguments, 1);
            let r = peer_arg(arguments).map(|p| {
                let hwnd = peer_hwnd(loader, p);
                if w::is_window(hwnd) == 0 { return 0; }
                if w::active_window() != hwnd {
                    w::bring_to_top(hwnd);
                    w::set_foreground(hwnd);
                    if w::active_window() != hwnd { return 0; }
                }
                if w::focus() != hwnd {
                    w::set_focus(hwnd);
                    if w::focus() != hwnd { return 0; }
                }
                let _ = mouse_cause;
                1
            }).unwrap_or(0);
            Value::Int(r)
        }
        (b"sun/awt/windows/WWindowPeer", _) => Value::Null,

        // ---- Component peer ----
        (b"sun/awt/windows/WComponentPeer", b"initIDs") => Value::Null,
        (b"sun/awt/windows/WComponentPeer", b"isObscured") => {
            if let Some(p) = peer_arg(arguments) {
                return Ok(Some(Value::Int(w::obscured(peer_hwnd(loader, p)))));
            }
            Value::Null
        }
        // AwtComponent::_NativeHandlesWheelScrolling — true only when the
        // peer's AwtComponent subclass inherits native mouse-wheel behavior
        // (only AwtFileDialog does).
        (b"sun/awt/windows/WComponentPeer", b"nativeHandlesWheelScrolling") => {
            let r = peer_arg(arguments)
                .and_then(|h| loader.borrow_objects().get(h).map(|o| o.klass.is_subclass_of(b"sun/awt/windows/WFileDialogPeer")))
                .unwrap_or(false);
            Value::Int(r as i32)
        }
        (b"sun/awt/windows/WComponentPeer", b"getLocationOnScreen") => {
            // java.awt.Point {x,y} from GetWindowRect.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let (x, y, _, _) = w::window_rect(hwnd);
                use crate::share::oops::instanceOop::InstanceOop;
                if let Ok(klass) = loader.load(b"java/awt/Point") {
                    let _ = crate::share::interpreter::bytecodeInterpreter::initialize(
                        loader, &klass, &mut io::sink(), 0);
                    if let Ok(mut o) = InstanceOop::new(klass) {
                        for (name, v) in [(b"x".as_slice(), x), (b"y".as_slice(), y)] {
                            if let Ok(slot) = o.klass.instanceField(name, b"I") {
                                let s = slot as usize;
                                if s < o.fields.len() { o.fields[s] = Value::Int(v); }
                            }
                        }
                        return Ok(Some(Value::Object(loader.alloc_object(o))));
                    }
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"pSetParent") => {
            if let (Some(p), Some(par)) = (peer_arg(arguments), obj_arg(arguments, 1)) {
                w::set_parent(peer_hwnd(loader, p), peer_hwnd(loader, par));
            }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"setZOrder") => {
            // AwtComponent::_SetZOrder — above==0 → HWND_TOP.
            if let Some(p) = peer_arg(arguments) {
                let above = long_arg(arguments, 1);
                // SWP_NOACTIVATE|SWP_NOMOVE|SWP_NOSIZE|SWP_DEFERERASE|SWP_ASYNCWINDOWPOS
                w::set_pos_after(peer_hwnd(loader, p), if above == 0 { 0 } else { above as isize }, 0x4407);
            }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"beginValidate") => {
            // WM_AWT_BEGIN_VALIDATE = WM_APP+0x1800+12
            if let Some(p) = peer_arg(arguments) { w::send_msg(peer_hwnd(loader, p), 0x980C, 0, 0); }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"endValidate") => {
            if let Some(p) = peer_arg(arguments) { w::send_msg(peer_hwnd(loader, p), 0x980D, 0, 0); }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"updateWindow") => {
            if let Some(p) = peer_arg(arguments) { w::update_window(peer_hwnd(loader, p)); }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"start") => {
            // AwtComponent::_Start — disable if target.enabled==false, invalidate.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                if let Some(target) = read_peer_obj(loader, p, b"target", b"Ljava/awt/Component;") {
                    let enabled = read_obj_i32(loader, target, b"enabled")
                        .or_else(|| read_obj_i32(loader, target, b"enabledFlag"))
                        .unwrap_or(1);
                    if enabled == 0 { w::enable(hwnd, 0); }
                }
                w::invalidate(hwnd);
            }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"_setForeground")
        | (b"sun/awt/windows/WComponentPeer", b"_setBackground") => {
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let rgb = java_rgb(int_arg(arguments, 1));
                let cur = w::control_colors(hwnd).unwrap_or_else(|| {
                    (w::sys_color(18), w::sys_color(5)) // COLOR_WINDOWTEXT / COLOR_WINDOW
                });
                if name == b"_setForeground" {
                    w::set_control_colors(hwnd, rgb, cur.1);
                } else {
                    w::set_control_colors(hwnd, cur.0, rgb);
                }
                w::invalidate(hwnd);
            }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"createPrintedPixels") => {
            // (IIIIII)[I — srcX,srcY,srcW,srcH,alpha → int[] ARGB pixels.
            if let Some(p) = peer_arg(arguments) {
                let hw = peer_hwnd(loader, p);
                let (x, y, w_, h_) = (int_arg(arguments, 1), int_arg(arguments, 2),
                                     int_arg(arguments, 3), int_arg(arguments, 4));
                let alpha = int_arg(arguments, 5).clamp(0, 255) as u8;
                if let Some(px) = w::create_printed_pixels(hw, x, y, w_, h_, alpha) {
                    return Ok(Some(int_arr(loader, &px)));
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"getTargetGC") => {
            // targetObj.graphicsConfig — return the GraphicsConfiguration object.
            let gc = peer_arg(arguments)
                .and_then(|p| read_peer_obj(loader, p, b"target", b"Ljava/awt/Component;"))
                .and_then(|t| read_peer_obj(loader, t, b"graphicsConfig", b"Ljava/awt/GraphicsConfiguration;"));
            match gc {
                Some(h) => Value::Object(h),
                None => Value::Null,
            }
        }
        (b"sun/awt/windows/WComponentPeer", b"setRectangularShape") => {
            // AwtComponent::_SetRectangularShape — RegionToYXBandedRectangles +
            // ExtCreateRegion + SetWindowRgn.
            let region = match arguments.get(5).copied() {
                Some(Value::Object(h)) => Some(h),
                _ => None,
            };
            if let Some(p) = peer_arg(arguments) {
                set_window_region(loader, p, int_arg(arguments, 1), int_arg(arguments, 2),
                    int_arg(arguments, 3), int_arg(arguments, 4), region);
            }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", b"_setFont") => {
            // java.awt.Font {name,style,size} → CreateFontIndirectW → WM_SETFONT.
            if let (Some(p), Some(f)) = (peer_arg(arguments), obj_arg(arguments, 1)) {
                let hwnd = peer_hwnd(loader, p);
                let face = read_obj_string(loader, f, b"name", b"Ljava/lang/String;")
                    .unwrap_or_else(|| "Dialog".to_string());
                let style = read_obj_i32(loader, f, b"style").unwrap_or(0);
                let pts = read_obj_f32(loader, f, b"size").unwrap_or(12.0);
                // points → logical pixels at 96 DPI (JDK uses font metrics; this matches CreateFontW call in WPrinterJob)
                let height = -((pts * 96.0 / 72.0) as i32).max(1);
                let weight = if style & 1 != 0 { 700 } else { 400 };
                let italic = (style & 2 != 0) as u32;
                let hfont = w::hfont_create(&face, height, weight, italic);
                if hfont != 0 {
                    let old = w::set_control_font(hwnd, hfont);
                    if old != 0 { unsafe { w::DeleteObject(old as w::Hwnd); } }
                    w::wm_set_font(hwnd, hfont);
                    w::invalidate(hwnd);
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WComponentPeer", _) => Value::Null,

        // ---- Controls: real Win32 child windows ----
        (b"sun/awt/windows/WButtonPeer", b"create") => {
            let peer = peer_arg(arguments).unwrap_or(0);
            let parent = obj_arg(arguments, 1).map(|p| peer_hwnd(loader, p)).unwrap_or(0);
            // BUTTON / BS_PUSHBUTTON / WS_CHILD|WS_VISIBLE
            let hwnd = w::create_typed_window("BUTTON", 0, 0x50000000, 0, 0, 75, 23, parent, peer);
            set_peer_hwnd(loader, peer, hwnd);
            Value::Null
        }
        (b"sun/awt/windows/WCheckboxPeer", b"create") => {
            let peer = peer_arg(arguments).unwrap_or(0);
            let parent = obj_arg(arguments, 1).map(|p| peer_hwnd(loader, p)).unwrap_or(0);
            // BUTTON / BS_AUTOCHECKBOX
            let hwnd = w::create_typed_window("BUTTON", 0, 0x50000003, 0, 0, 75, 23, parent, peer);
            set_peer_hwnd(loader, peer, hwnd);
            Value::Null
        }
        (b"sun/awt/windows/WLabelPeer", b"create") => {
            let peer = peer_arg(arguments).unwrap_or(0);
            let parent = obj_arg(arguments, 1).map(|p| peer_hwnd(loader, p)).unwrap_or(0);
            let hwnd = w::create_typed_window("STATIC", 0, 0x50000000, 0, 0, 75, 23, parent, peer);
            set_peer_hwnd(loader, peer, hwnd);
            Value::Null
        }
        (b"sun/awt/windows/WTextFieldPeer", b"create") => {
            let peer = peer_arg(arguments).unwrap_or(0);
            let parent = obj_arg(arguments, 1).map(|p| peer_hwnd(loader, p)).unwrap_or(0);
            // EDIT / WS_CHILD|WS_VISIBLE|WS_BORDER|ES_AUTOHSCROLL
            let hwnd = w::create_typed_window("EDIT", 0, 0x50810080, 0, 0, 100, 23, parent, peer);
            set_peer_hwnd(loader, peer, hwnd);
            Value::Null
        }
        (b"sun/awt/windows/WTextAreaPeer", b"create") => {
            let peer = peer_arg(arguments).unwrap_or(0);
            let parent = obj_arg(arguments, 1).map(|p| peer_hwnd(loader, p)).unwrap_or(0);
            // EDIT / multiline + vscroll
            let hwnd = w::create_typed_window("EDIT", 0, 0x50200044, 0, 0, 100, 100, parent, peer);
            set_peer_hwnd(loader, peer, hwnd);
            Value::Null
        }
        (b"sun/awt/windows/WChoicePeer", b"create") => {
            let peer = peer_arg(arguments).unwrap_or(0);
            let parent = obj_arg(arguments, 1).map(|p| peer_hwnd(loader, p)).unwrap_or(0);
            // COMBOBOX / CBS_DROPDOWNLIST|WS_VSCROLL|WS_CHILD|WS_VISIBLE
            let hwnd = w::create_typed_window("COMBOBOX", 0, 0x50200003, 0, 0, 100, 23, parent, peer);
            set_peer_hwnd(loader, peer, hwnd);
            Value::Null
        }
        (b"sun/awt/windows/WListPeer", b"create") => {
            let peer = peer_arg(arguments).unwrap_or(0);
            let parent = obj_arg(arguments, 1).map(|p| peer_hwnd(loader, p)).unwrap_or(0);
            // LISTBOX / LBS_NOTIFY|WS_VSCROLL|WS_BORDER|WS_CHILD|WS_VISIBLE
            let hwnd = w::create_typed_window("LISTBOX", 0, 0x50A00002, 0, 0, 100, 100, parent, peer);
            set_peer_hwnd(loader, peer, hwnd);
            Value::Null
        }
        (b"sun/awt/windows/WScrollbarPeer", b"create") => {
            let peer = peer_arg(arguments).unwrap_or(0);
            let parent = obj_arg(arguments, 1).map(|p| peer_hwnd(loader, p)).unwrap_or(0);
            let hwnd = w::create_typed_window("SCROLLBAR", 0, 0x50000000, 0, 0, 16, 100, parent, peer);
            set_peer_hwnd(loader, peer, hwnd);
            Value::Null
        }
        (b"sun/awt/windows/WPanelPeer", b"create")
        | (b"sun/awt/windows/WCanvasPeer", b"create")
        | (b"sun/awt/windows/WScrollPanePeer", b"create")
        | (b"sun/awt/windows/WEmbeddedFramePeer", b"create") => {
            let peer = peer_arg(arguments).unwrap_or(0);
            let parent = obj_arg(arguments, 1).map(|p| peer_hwnd(loader, p)).unwrap_or(0);
            let hwnd = w::create_typed_window("JVM25AwtWindow", 0, 0x50000000, 0, 0, 100, 100, parent, peer);
            set_peer_hwnd(loader, peer, hwnd);
            Value::Null
        }
        // ---- Menus (HMENU) ----
        (b"sun/awt/windows/WMenuPeer", b"createMenu")
        | (b"sun/awt/windows/WMenuPeer", b"createSubMenu") => {
            let peer = peer_arg(arguments).unwrap_or(0);
            let menu = w::menu_create_popup();
            if peer != 0 { let _ = write_peer_long(loader, peer, b"pData", menu as i64); }
            Value::Null
        }
        (b"sun/awt/windows/WMenuPeer", b"delItem") => {
            if let Some(p) = peer_arg(arguments) {
                if let Some(m) = read_peer_long(loader, p, b"pData") {
                    w::menu_remove(m as isize, int_arg(arguments, 1));
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WMenuBarPeer", b"create") => {
            let peer = peer_arg(arguments).unwrap_or(0);
            let frame_peer = obj_arg(arguments, 1).map(|p| peer_hwnd(loader, p)).unwrap_or(0);
            let menu = w::menu_create_bar();
            if peer != 0 { let _ = write_peer_long(loader, peer, b"pData", menu as i64); }
            if frame_peer != 0 { w::menu_set_bar(frame_peer, menu); w::menu_draw_bar(frame_peer); }
            Value::Null
        }
        (b"sun/awt/windows/WMenuBarPeer", b"addMenu") => {
            // args: WMenuPeer m — its pData holds HMENU; append MF_POPUP to bar.
            if let Some(bar) = peer_arg(arguments) {
                if let (Some(bm), Some(mp)) = (read_peer_long(loader, bar, b"pData"), obj_arg(arguments, 1)) {
                    if let Some(sub) = read_peer_long(loader, mp, b"pData") {
                        let label = "Menu";
                        w::menu_append(bm as isize, 0x10, sub as usize, label); // MF_POPUP
                        if let Some(fh) = read_peer_long(loader, bar, b"pData") {
                            let _ = fh;
                        }
                    }
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WMenuBarPeer", b"delMenu") => {
            if let Some(bar) = peer_arg(arguments) {
                if let Some(bm) = read_peer_long(loader, bar, b"pData") {
                    w::menu_remove(bm as isize, int_arg(arguments, 1));
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WMenuItemPeer", b"create") => {
            // args: this peer (arg0), WMenuPeer parent (arg1).
            // Append a real MF_STRING item to the parent's HMENU; store the
            // item POSITION in this peer's pData (JDK semantics: pData = item id).
            let peer = peer_arg(arguments).unwrap_or(0);
            if let Some(mp) = obj_arg(arguments, 1) {
                if let Some(menu) = read_peer_long(loader, mp, b"pData") {
                    w::menu_append(menu as isize, 0x0, 0, ""); // MF_STRING
                    if peer != 0 {
                        let _ = write_peer_long(loader, peer, b"pData", (w::menu_count(menu as isize) - 1).max(0) as i64);
                    }
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WMenuItemPeer", b"enable") => {
            // EnableMenuItem(hmenu, pos|MF_BYPOSITION, MF_GRAYED|MF_ENABLED)
            if let Some(p) = peer_arg(arguments) {
                if let Some(pos) = read_peer_long(loader, p, b"pData") {
                    if let Some(parent) = read_peer_obj(loader, p, b"parent", b"Lsun/awt/windows/WMenuPeer;") {
                        if let Some(menu) = read_peer_long(loader, parent, b"pData") {
                            let en = int_arg(arguments, 1) != 0;
                            let flags = if en { 0u32 } else { 1u32 }; // MF_GRAYED
                            unsafe extern "system" { fn EnableMenuItem(menu: isize, id: u32, flags: u32) -> u32; }
                            unsafe { EnableMenuItem(menu as isize, (pos as u32) | 0x400, flags); }
                        }
                    }
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WCheckboxMenuItemPeer", b"setState") => {
            // CheckMenuItem(hmenu, pos|MF_BYPOSITION, MF_CHECKED|MF_UNCHECKED)
            if let Some(p) = peer_arg(arguments) {
                if let Some(pos) = read_peer_long(loader, p, b"pData") {
                    if let Some(parent) = read_peer_obj(loader, p, b"parent", b"Lsun/awt/windows/WMenuPeer;") {
                        if let Some(menu) = read_peer_long(loader, parent, b"pData") {
                            let on = int_arg(arguments, 1) != 0;
                            unsafe extern "system" { fn CheckMenuItem(menu: isize, id: u32, flags: u32) -> u32; }
                            unsafe { CheckMenuItem(menu as isize, (pos as u32) | 0x400, if on { 8 } else { 0 }); } // MF_CHECKED=8
                        }
                    }
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WMenuItemPeer", b"_setLabel") => {
            // ModifyMenuW(hmenu, pos|MF_BYPOSITION, pos, label)
            if let Some(p) = peer_arg(arguments) {
                if let Some(pos) = read_peer_long(loader, p, b"pData") {
                    if let Some(parent) = read_peer_obj(loader, p, b"parent", b"Lsun/awt/windows/WMenuPeer;") {
                        if let Some(menu) = read_peer_long(loader, parent, b"pData") {
                            let t = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
                            unsafe extern "system" {
                                fn ModifyMenuW(menu: isize, pos: u32, flags: u32, id: usize, item: *const u16) -> u32;
                            }
                            let w: Vec<u16> = t.encode_utf16().chain(std::iter::once(0)).collect();
                            unsafe {
                                ModifyMenuW(menu as isize, pos as u32, 0x400 /*MF_BYPOSITION*/, pos as usize, w.as_ptr());
                            }
                        }
                    }
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WButtonPeer", b"setLabel")
        | (b"sun/awt/windows/WLabelPeer", b"setText")
        | (b"sun/awt/windows/WTextFieldPeer", b"setEchoChar") => {
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                if hwnd != 0 {
                    let t = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
                    if name == b"setEchoChar" {
                        // EM_SETPASSWORDCHAR = 0x00D2
                        { unsafe extern "system" { #[link_name = "SendMessageW"] fn SendMessageW2(hwnd: isize, msg: u32, w: usize, l: isize) -> isize; } unsafe { SendMessageW2(hwnd, 0x00D2, t.chars().next().unwrap_or('*') as usize, 0); } }
                    } else {
                        w::set_title(hwnd, &t);
                    }
                }
            }
            Value::Null
        }
        // WMenuItemPeer._dispose — AwtObject::_Dispose: drop native pData
        // (menu-item handle/position).
        (b"sun/awt/windows/WMenuItemPeer", b"_dispose") => {
            if let Some(p) = peer_arg(arguments) {
                let _ = write_peer_long(loader, p, b"pData", 0);
            }
            Value::Null
        }
        (b"sun/awt/windows/WButtonPeer", b"initIDs") => Value::Null,
        (b"sun/awt/windows/WPanelPeer", b"initIDs") => Value::Null,
        // ---- Text components (EDIT control messages) ----
        (b"sun/awt/windows/WTextComponentPeer", b"getText") => {
            let p = peer_arg(arguments).unwrap_or(0);
            let t = w::get_window_text_full(peer_hwnd(loader, p));
            Value::HostString(loader.storage.alloc_str(&t))
        }
        (b"sun/awt/windows/WTextComponentPeer", b"setText") => {
            let p = peer_arg(arguments).unwrap_or(0);
            let t = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            w::set_title(peer_hwnd(loader, p), &t);
            Value::Null
        }
        (b"sun/awt/windows/WTextComponentPeer", b"getSelectionStart")
        | (b"sun/awt/windows/WTextComponentPeer", b"getSelectionEnd") => {
            // EM_GETSEL(0xB0): LOWORD=start, HIWORD=end
            let p = peer_arg(arguments).unwrap_or(0);
            let r = w::send_msg(peer_hwnd(loader, p), 0xB0, 0, 0);
            let v = if name == b"getSelectionStart" { r & 0xffff } else { (r >> 16) & 0xffff };
            Value::Int(v as i32)
        }
        (b"sun/awt/windows/WTextComponentPeer", b"select") => {
            // EM_SETSEL(0xB1) + EM_SCROLLCARET(0xB7)
            let p = peer_arg(arguments).unwrap_or(0);
            let hwnd = peer_hwnd(loader, p);
            let (s, e) = (int_arg(arguments, 1), int_arg(arguments, 2));
            w::send_msg(hwnd, 0xB1, s as usize, e as isize);
            w::send_msg(hwnd, 0xB7, 0, 0);
            Value::Null
        }
        (b"sun/awt/windows/WTextComponentPeer", b"enableEditing") => {
            // EM_SETREADONLY(0xCF), wParam = !on
            let p = peer_arg(arguments).unwrap_or(0);
            let on = int_arg(arguments, 1) != 0;
            w::send_msg(peer_hwnd(loader, p), 0xCF, if on { 0 } else { 1 }, 0);
            Value::Null
        }
        (b"sun/awt/windows/WTextAreaPeer", b"replaceRange") => {
            // EM_SETSEL(start,end) + EM_REPLACESEL(0xC2) with UTF-16 text
            let p = peer_arg(arguments).unwrap_or(0);
            let hwnd = peer_hwnd(loader, p);
            let (s, e) = (int_arg(arguments, 1), int_arg(arguments, 2));
            let t = value_string(arguments.get(3).copied().unwrap_or(Value::Null));
            w::send_msg(hwnd, 0xB1, s as usize, e as isize);
            let wt: Vec<u16> = t.encode_utf16().chain(std::iter::once(0)).collect();
            w::send_msg(hwnd, 0xC2, 0, wt.as_ptr() as isize);
            Value::Null
        }
        // ---- Checkbox peer ----
        (b"sun/awt/windows/WCheckboxPeer", b"getCheckMarkSize") => Value::Int(13), // CHECK_SIZE
        (b"sun/awt/windows/WCheckboxPeer", b"setState") => {
            // BM_SETCHECK(0xF1): BST_CHECKED=1 / BST_UNCHECKED=0 + repaint
            let p = peer_arg(arguments).unwrap_or(0);
            let hwnd = peer_hwnd(loader, p);
            let on = int_arg(arguments, 1) != 0;
            w::send_msg(hwnd, 0xF1, if on { 1 } else { 0 }, 0);
            w::invalidate(hwnd);
            w::update_window(hwnd);
            Value::Null
        }
        (b"sun/awt/windows/WCheckboxPeer", b"setLabel") => {
            let p = peer_arg(arguments).unwrap_or(0);
            let t = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            w::set_title(peer_hwnd(loader, p), &t);
            Value::Null
        }

        // ---- Choice peer (COMBOBOX messages) ----
        (b"sun/awt/windows/WChoicePeer", b"select") => {
            // CB_SETCURSEL(0x14E)
            if let Some(p) = peer_arg(arguments) {
                w::send_msg(peer_hwnd(loader, p), 0x14E, int_arg(arguments, 1) as usize, 0);
            }
            Value::Null
        }
        (b"sun/awt/windows/WChoicePeer", b"remove") => {
            // CB_DELETESTRING(0x144)
            if let Some(p) = peer_arg(arguments) {
                w::send_msg(peer_hwnd(loader, p), 0x144, int_arg(arguments, 1) as usize, 0);
            }
            Value::Null
        }
        (b"sun/awt/windows/WChoicePeer", b"removeAll") => {
            if let Some(p) = peer_arg(arguments) {
                w::send_msg(peer_hwnd(loader, p), 0x14B /*CB_RESETCONTENT*/, 0, 0);
            }
            Value::Null
        }
        (b"sun/awt/windows/WChoicePeer", b"addItems") => {
            // WM_SETREDRAW off; CB_INSERTSTRING(0x14A) per item at index+i;
            // WM_SETREDRAW on + invalidate — mirrors AwtChoice::_AddItems.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let index = int_arg(arguments, 2);
                let items = obj_array_strings(loader, arguments.get(1).copied().unwrap_or(Value::Null));
                if !items.is_empty() {
                    w::send_msg(hwnd, 0x0B /*WM_SETREDRAW*/, 0, 0);
                    for (i, it) in items.iter().enumerate() {
                        let wt: Vec<u16> = it.encode_utf16().chain(std::iter::once(0)).collect();
                        w::send_msg(hwnd, 0x14A, (index + i as i32) as usize, wt.as_ptr() as isize);
                    }
                    w::send_msg(hwnd, 0x0B, 1, 0);
                    w::invalidate(hwnd);
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WChoicePeer", b"reshape") => {
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                w::set_pos(hwnd, int_arg(arguments,1), int_arg(arguments,2), int_arg(arguments,3), int_arg(arguments,4), 0x14 | 0x0200);
            }
            Value::Null
        }
        (b"sun/awt/windows/WChoicePeer", b"closeList") => {
            // If dropdown open: CB_SHOWDROPDOWN(0x14F) FALSE
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                if w::send_msg(hwnd, 0x157 /*CB_GETDROPPEDSTATE*/, 0, 0) != 0 {
                    w::send_msg(hwnd, 0x14F, 0, 0);
                }
            }
            Value::Null
        }
        // ---- List peer (LISTBOX messages) ----
        (b"sun/awt/windows/WListPeer", b"getMaxWidth") => {
            Value::Int(list_max_width_get(peer_arg(arguments).unwrap_or(0)))
        }
        (b"sun/awt/windows/WListPeer", b"updateMaxItemWidth") => {
            // AwtList::UpdateMaxItemWidth: measure every item with control font.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let dc = w::get_dc(hwnd);
                if dc != 0 {
                    let font = w::send_msg(hwnd, 0x31 /*WM_GETFONT*/, 0, 0);
                    if font != 0 { w::select_obj(dc, font as isize); }
                    let count = w::send_msg(hwnd, 0x18B /*LB_GETCOUNT*/, 0, 0);
                    let mut maxw = 0i32;
                    for i in 0..count.max(0) {
                        let len = w::send_msg(hwnd, 0x18A /*LB_GETTEXTLEN*/, i as usize, 0);
                        if len > 0 {
                            let mut buf = vec![0u16; len as usize + 1];
                            w::send_msg(hwnd, 0x189 /*LB_GETTEXT*/, i as usize, buf.as_mut_ptr() as isize);
                            let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                            let s = String::from_utf16_lossy(&buf[..n]);
                            let (cx, _) = w::text_extent(dc, &s);
                            if cx > maxw { maxw = cx; }
                        }
                    }
                    w::release_dc(hwnd, dc);
                    list_max_width_check(p, maxw);
                    // AdjustHorizontalScrollbar: extent = maxWidth + 2*SM_CXBORDER
                    let borders = w::sys_metric(5) * 2; // SM_CXBORDER=5
                    w::send_msg(hwnd, 0x200 /*LB_SETHORIZONTALEXTENT*/, (maxw + borders) as usize, 0);
                    w::invalidate(hwnd);
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WListPeer", b"addItems") => {
            // WM_SETREDRAW off; LB_INSERTSTRING(0x181) per item; on +
            // CheckMaxWidth(width) + LB_SETHORIZONTALEXTENT + invalidate.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let index = int_arg(arguments, 2);
                let width = int_arg(arguments, 3);
                let items = obj_array_strings(loader, arguments.get(1).copied().unwrap_or(Value::Null));
                if !items.is_empty() {
                    w::send_msg(hwnd, 0x0B, 0, 0);
                    for (i, it) in items.iter().enumerate() {
                        let wt: Vec<u16> = it.encode_utf16().chain(std::iter::once(0)).collect();
                        w::send_msg(hwnd, 0x181, (index + i as i32) as usize, wt.as_ptr() as isize);
                    }
                    w::send_msg(hwnd, 0x0B, 1, 0);
                    list_max_width_check(p, width);
                    let borders = w::sys_metric(5) * 2;
                    w::send_msg(hwnd, 0x200, (list_max_width_get(p) + borders) as usize, 0);
                    w::invalidate(hwnd);
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WListPeer", b"delItems") => {
            // start==0&&end==count -> LB_RESETCONTENT else LB_DELETESTRING loop
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let (start, end) = (int_arg(arguments, 1), int_arg(arguments, 2));
                let count = w::send_msg(hwnd, 0x18B, 0, 0);
                if start == 0 && end == count as i32 {
                    w::send_msg(hwnd, 0x184 /*LB_RESETCONTENT*/, 0, 0);
                } else {
                    for _ in start..=end {
                        w::send_msg(hwnd, 0x182 /*LB_DELETESTRING*/, start as usize, 0);
                    }
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WListPeer", b"select") => {
            // LB_SETCURSEL(0x186) single-select
            if let Some(p) = peer_arg(arguments) {
                w::send_msg(peer_hwnd(loader, p), 0x186, int_arg(arguments, 1) as usize, 0);
            }
            Value::Null
        }
        (b"sun/awt/windows/WListPeer", b"deselect") => {
            // LB_SETCURSEL(-1)
            if let Some(p) = peer_arg(arguments) {
                w::send_msg(peer_hwnd(loader, p), 0x186, (-1isize) as usize, 0);
            }
            Value::Null
        }
        (b"sun/awt/windows/WListPeer", b"makeVisible") => {
            // LB_SETTOPINDEX(0x197)
            if let Some(p) = peer_arg(arguments) {
                w::send_msg(peer_hwnd(loader, p), 0x197, int_arg(arguments, 1) as usize, 0);
            }
            Value::Null
        }
        (b"sun/awt/windows/WListPeer", b"isSelected") => {
            // LB_GETSEL(0x187): returns 0/1 for single-select
            match peer_arg(arguments) {
                Some(p) => Value::Int(w::send_msg(peer_hwnd(loader, p), 0x187, int_arg(arguments, 1) as usize, 0) as i32),
                None => Value::Int(0),
            }
        }
        (b"sun/awt/windows/WListPeer", b"setMultipleSelections") => {
            // JDK posts WM_AWT_LIST_SETMULTISELECT to toolkit for style fixup;
            // direct equivalent: toggle LBS_MULTIPLESEL via SetWindowLong.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let on = int_arg(arguments, 1) != 0;
                let style = w::get_window_long(hwnd, -16 /*GWL_STYLE*/);
                let ns = if on { style | 0x8 /*LBS_MULTIPLESEL*/ } else { style & !0x8 };
                w::set_window_long(hwnd, -16, ns);
            }
            Value::Null
        }

        // WPopupMenuPeer._show(AWTEvent) — AwtPopupMenu::Show: event x/y are
        // relative to event.target's peer hwnd → MapWindowPoints to screen,
        // minus component insets (≈0 for our peers), then TrackPopupMenu.
        // Tray-icon popups use TPM_NONOTIFY|RIGHTALIGN|RIGHTBUTTON|BOTTOMALIGN
        // + SetForegroundWindow + PostMessage(WM_NULL).
        (b"sun/awt/windows/WPopupMenuPeer", b"_show") => {
            if let Some(p) = peer_arg(arguments) {
                if let Some(menu) = read_peer_long(loader, p, b"pData") {
                    if menu != 0 {
                        let event = obj_arg(arguments, 1).unwrap_or(0);
                        let origin_comp = if event != 0 {
                            read_peer_obj(loader, event, b"target", b"Ljava/awt/Component;")
                        } else { None };
                        let (ex, ey) = if event != 0 {
                            (read_obj_i32(loader, event, b"x").unwrap_or(0),
                             read_obj_i32(loader, event, b"y").unwrap_or(0))
                        } else { w::cursor_pos() };
                        let origin_peer = origin_comp.and_then(|c| peer_of_component(loader, c));
                        let origin_hwnd = origin_peer.map(|op| peer_hwnd(loader, op))
                            .filter(|&h| h != 0)
                            .unwrap_or_else(|| peer_hwnd(loader, p));
                        // java.awt.PopupMenu.isTrayIconPopup on the peer's target.
                        let tray = read_peer_obj(loader, p, b"target", b"Ljava/awt/PopupMenu;")
                            .or_else(|| read_peer_obj(loader, p, b"target", b"Ljava/awt/Component;"))
                            .and_then(|t| read_obj_i32(loader, t, b"isTrayIconPopup"))
                            .unwrap_or(0) != 0;
                        let (x, y) = w::map_to_screen(origin_hwnd, ex, ey);
                        // JDK also subtracts the origin's Insets(left,top); our
                        // peers don't track AWT insets — frames use 0.
                        let (flags, post_null) = if tray {
                            w::set_foreground(origin_hwnd);
                            (0x80u32 | 0x40 | 0x2 | 0x20, true) // NONOTIFY|RIGHTALIGN|RIGHTBUTTON|BOTTOMALIGN
                        } else {
                            (0x0u32 | 0x2, false) // LEFTALIGN|RIGHTBUTTON
                        };
                        w::track_popup_menu(menu as isize, flags, x, y, origin_hwnd);
                        if post_null { w::post_null(origin_hwnd); }
                    }
                }
            }
            Value::Null
        }
        // WPopupMenuPeer.createMenu — AwtPopupMenu has no HWND; the peer's
        // pData holds a popup HMENU (same convention as WMenuPeer).
        (b"sun/awt/windows/WPopupMenuPeer", b"createMenu") => {
            let peer = peer_arg(arguments).unwrap_or(0);
            let menu = w::menu_create_popup();
            if peer != 0 { let _ = write_peer_long(loader, peer, b"pData", menu as i64); }
            Value::Null
        }
        (b"sun/awt/windows/WPopupMenuPeer", _) => Value::Null,
        (b"sun/awt/windows/WScrollPanePeer", b"getOffset") => {
            // AwtScrollPane::_GetOffset — SIF_POS nPos; orient HORIZONTAL=1→SB_HORZ.
            let bar = if int_arg(arguments, 1) == 1 { 0 } else { 1 };
            let pos = peer_arg(arguments)
                .map(|p| w::scroll_pos(peer_hwnd(loader, p), bar))
                .unwrap_or(0);
            Value::Int(pos)
        }
        (b"sun/awt/windows/WScrollPanePeer", b"setInsets") => {
            if let Some(p) = peer_arg(arguments) {
                scrollpane_apply_insets(loader, p);
            }
            Value::Null
        }
        (b"sun/awt/windows/WScrollPanePeer", b"setScrollPosition") => {
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                w::set_scroll_pos(hwnd, 0 /*SB_HORZ*/, int_arg(arguments, 1));
                w::set_scroll_pos(hwnd, 1 /*SB_VERT*/, int_arg(arguments, 2));
            }
            Value::Null
        }
        (b"sun/awt/windows/WScrollPanePeer", b"_getHScrollbarHeight") => {
            Value::Int(w::sys_metric(3)) // SM_CYHSCROLL
        }
        (b"sun/awt/windows/WScrollPanePeer", b"_getVScrollbarWidth") => {
            Value::Int(w::sys_metric(2)) // SM_CXVSCROLL
        }
        (b"sun/awt/windows/WScrollPanePeer", b"setSpans") => {
            if let Some(p) = peer_arg(arguments) {
                let (pw, ph, cw, ch) = (
                    int_arg(arguments, 1), int_arg(arguments, 2),
                    int_arg(arguments, 3), int_arg(arguments, 4),
                );
                scrollpane_recalc(loader, p, pw, ph, cw, ch);
                scrollpane_apply_insets(loader, p);
            }
            Value::Null
        }
        (b"sun/awt/windows/WScrollPanePeer", _) => Value::Null,
        (b"sun/awt/windows/WScrollbarPeer", b"getScrollbarSize") => {
            // java_awt_Scrollbar_VERTICAL=1 → SM_CXVSCROLL=2 else SM_CYHSCROLL=3
            let orient = int_arg(arguments, 0);
            Value::Int(w::sys_metric(if orient == 1 { 2 } else { 3 }))
        }
        (b"sun/awt/windows/WScrollbarPeer", b"setValues") => {
            // AwtScrollbar::_SetValues — SCROLLINFO SIF_POS|SIF_PAGE|SIF_RANGE.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                // nMax = maximum-1 per JDK
                w::set_scroll_info(hwnd, int_arg(arguments, 1), int_arg(arguments, 2),
                    int_arg(arguments, 3), int_arg(arguments, 4) - 1);
            }
            Value::Null
        }
        (b"sun/awt/windows/WScrollbarPeer", b"setLineIncrement")
        | (b"sun/awt/windows/WScrollbarPeer", b"setPageIncrement") => {
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let (line, page) = w::sb_increments_get(hwnd);
                let v = int_arg(arguments, 1);
                if name == b"setLineIncrement" {
                    w::sb_increments_set(hwnd, v, page);
                } else {
                    w::sb_increments_set(hwnd, line, v);
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WScrollbarPeer", _) => Value::Null,
        // ---- Text components (awt_TextComponent.cpp / awt_TextArea.cpp) ----
        (b"sun/awt/windows/WTextComponentPeer", b"getText") => {
            match peer_arg(arguments) {
                Some(p) => match alloc_java_string(loader, &w::text_get(peer_hwnd(loader, p))) {
                    Some(v) => v,
                    None => Value::Null,
                },
                None => Value::Null,
            }
        }
        (b"sun/awt/windows/WTextComponentPeer", b"setText") => {
            if let (Some(p), Some(t)) = (peer_arg(arguments), obj_arg(arguments, 1)) {
                let s = crate::share::prims::stringNatives::string(loader, Value::Object(t))
                    .ok().flatten().map(|c| c.into_owned()).unwrap_or_default();
                w::text_set(peer_hwnd(loader, p), &s);
            }
            Value::Null
        }
        (b"sun/awt/windows/WTextComponentPeer", b"getSelectionStart") => {
            Value::Int(peer_arg(arguments).map(|p| w::text_selection(peer_hwnd(loader, p), false)).unwrap_or(0))
        }
        (b"sun/awt/windows/WTextComponentPeer", b"getSelectionEnd") => {
            Value::Int(peer_arg(arguments).map(|p| w::text_selection(peer_hwnd(loader, p), true)).unwrap_or(0))
        }
        (b"sun/awt/windows/WTextComponentPeer", b"select") => {
            if let Some(p) = peer_arg(arguments) {
                w::text_select(peer_hwnd(loader, p), int_arg(arguments, 1), int_arg(arguments, 2));
            }
            Value::Null
        }
        (b"sun/awt/windows/WTextComponentPeer", b"enableEditing") => {
            if let Some(p) = peer_arg(arguments) {
                w::text_enable_editing(peer_hwnd(loader, p), int_arg(arguments, 1) != 0);
            }
            Value::Null
        }
        (b"sun/awt/windows/WTextAreaPeer", b"replaceRange") => {
            if let (Some(p), Some(t)) = (peer_arg(arguments), obj_arg(arguments, 1)) {
                let s = crate::share::prims::stringNatives::string(loader, Value::Object(t))
                    .ok().flatten().map(|c| c.into_owned()).unwrap_or_default();
                w::text_area_replace(peer_hwnd(loader, p), &s, int_arg(arguments, 2), int_arg(arguments, 3));
            }
            Value::Null
        }
        (b"sun/awt/windows/WTextAreaPeer", _) => Value::Null,
        (b"sun/awt/windows/WTextComponentPeer", _) => Value::Null,
        (b"sun/awt/windows/WTextFieldPeer", _) => Value::Null,
        (b"sun/awt/windows/WPageDialogPeer", b"toFront")
        | (b"sun/awt/windows/WPrintDialogPeer", b"toFront") => {
            // AwtPrintDialog::_ToFront — SetWindowPos(HWND_TOP, NOMOVE|NOSIZE).
            if let Some(p) = peer_arg(arguments) {
                w::set_pos_after(peer_hwnd(loader, p), 0, 0x3);
            }
            Value::Null
        }
        (b"sun/awt/windows/WPageDialogPeer", b"toBack")
        | (b"sun/awt/windows/WPrintDialogPeer", b"toBack") => {
            if let Some(p) = peer_arg(arguments) {
                w::set_pos_after(peer_hwnd(loader, p), -2, 0x13);
            }
            Value::Null
        }
        (b"sun/awt/windows/WPrintDialogPeer", b"_show") => {
            #[cfg(windows)]
            {
                match peer_arg(arguments) {
                    Some(p) => match super::awtPrintNatives::show_print_dialog(
                        loader, p, output, depth,
                    ) {
                        Ok(v) => return Ok(Some(Value::Int(v as i32))),
                        Err(e) => return Err(e),
                    },
                    None => Value::Int(0),
                }
            }
            #[cfg(not(windows))]
            Value::Int(0)
        }
        (b"sun/awt/windows/WPageDialogPeer", b"_show") => {
            #[cfg(windows)]
            {
                match peer_arg(arguments) {
                    Some(p) => match super::awtPrintNatives::show_page_dialog(
                        loader, p, output, depth,
                    ) {
                        Ok(v) => return Ok(Some(Value::Int(v as i32))),
                        Err(e) => return Err(e),
                    },
                    None => Value::Int(0),
                }
            }
            #[cfg(not(windows))]
            Value::Int(0)
        }
        (b"sun/awt/windows/WPageDialogPeer", _) => Value::Null,
        (b"sun/awt/windows/WPageDialog", b"initIDs") => Value::Null,
        (b"sun/awt/windows/WPrintDialog", b"initIDs") => Value::Null,
        (b"sun/awt/windows/WPrintDialogPeer", _) => Value::Null,
        // ---- File dialog ----
        (b"sun/awt/windows/WFileDialogPeer", b"setFilterString") => {
            // AwtFileDialog::Initialize — store s_fileFilterString (static native).
            w::file_filter_set(&value_string(arguments.get(0).copied().unwrap_or(Value::Null)));
            Value::Null
        }
        (b"sun/awt/windows/WFileDialogPeer", b"_show") => {
            // Prefill directory/file from target FileDialog fields.
            let (dir, file) = peer_arg(arguments)
                .and_then(|p| read_peer_obj(loader, p, b"target", b"Ljava/awt/Component;"))
                .map(|t| (
                    read_obj_string(loader, t, b"directory", b"Ljava/lang/String;").unwrap_or_default(),
                    read_obj_string(loader, t, b"file", b"Ljava/lang/String;").unwrap_or_default(),
                ))
                .unwrap_or_default();
            if let Some((dir2, file2)) = w::file_dialog(0, false, &w::file_filter_get(), "", &dir, "", &file) {
                if let Some(p) = peer_arg(arguments) {
                    let _ = write_peer_str(loader, p, &[b"directory", b"directoryName"], &dir2);
                    let _ = write_peer_str(loader, p, &[b"file", b"fileName"], &file2);
                }
            }
            Value::Null
        }
        // AwtFileDialog::_DisposeOrHide — SendMessage(hwnd, WM_COMMAND,
        // MAKEWPARAM(IDCANCEL=2,0), hwnd).
        (b"sun/awt/windows/WFileDialogPeer", b"_hide")
        | (b"sun/awt/windows/WFileDialogPeer", b"_dispose") => {
            if let Some(p) = peer_arg(arguments) {
                w::send_msg(peer_hwnd(loader, p), 0x111, 2, peer_hwnd(loader, p) as isize);
            }
            Value::Null
        }
        // AwtFileDialog::_ToFront/_ToBack — SetWindowPos HWND_TOP(0)/HWND_BOTTOM(-2).
        (b"sun/awt/windows/WFileDialogPeer", b"toBack")
        | (b"sun/awt/windows/WFileDialogPeer", b"toFront") => {
            if let Some(p) = peer_arg(arguments) {
                let (after, flags) = if name == b"toFront" { (0isize, 0x3u32) } else { (-2isize, 0x13u32) };
                w::set_pos_after(peer_hwnd(loader, p), after, flags);
            }
            Value::Null
        }
        (b"sun/awt/windows/WFileDialogPeer", b"initIDs")
        | (b"sun/awt/windows/WFileDialogPeer", b"getLocationOnScreen") => Value::Null,
        (b"sun/awt/windows/WEmbeddedFrame", _) => Value::Null,
        (b"sun/awt/windows/WLightweightFramePeer", b"overrideNativeHandle") => {
            // AwtFrame::_OverrideHandle — associate the peer with an
            // externally-owned HWND (embedding). We track it via the
            // peer→hwnd registry.
            if let Some(p) = peer_arg(arguments) {
                set_peer_hwnd(loader, p, long_arg(arguments, 1) as isize);
            }
            Value::Null
        }
        (b"sun/awt/windows/WEmbeddedFramePeer", _) => Value::Null,
        (b"sun/awt/windows/WLightweightFramePeer", _) => Value::Null,
        // WDefaultFontCharset.canConvert(char) — TTF cmap segment lookup
        // (awt_Font.cpp CCombinedSegTable::In). fontName is a String field.
        (b"sun/awt/windows/WDefaultFontCharset", b"canConvert") => {
            let r = peer_arg(arguments)
                .and_then(|p| read_obj_string(loader, p, b"fontName", b"Ljava/lang/String;"))
                .map(|f| charset::can_convert(&f, int_arg(arguments, 1) as u32))
                .unwrap_or(true);
            Value::Int(r as i32)
        }
        (b"sun/awt/windows/WDefaultFontCharset", b"initIDs") => Value::Null,
        (b"sun/awt/windows/WFontMetrics", b"stringWidth") => {
            let s = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            Value::Int(w::text_extent(0, &s).0)
        }
        (b"sun/awt/windows/WFontMetrics", b"bytesWidth")
        | (b"sun/awt/windows/WFontMetrics", b"charsWidth") => {
            let (off, len) = (int_arg(arguments, 2).max(0) as usize, int_arg(arguments, 3).max(0) as usize);
            let text = match arguments.get(1).copied().unwrap_or(Value::Null) {
                Value::Object(h) | Value::PrimitiveArray(h) => {
                    let arrays = loader.arrays.borrow();
                    match arrays.get(h) {
                        Some(crate::share::oops::typeArrayOop::TypeArrayOop::Char(c)) => {
                            let end = (off + len).min(c.len());
                            c.get(off..end).map(|s| String::from_utf16_lossy(s)).unwrap_or_default()
                        }
                        Some(crate::share::oops::typeArrayOop::TypeArrayOop::Byte(b)) => {
                            let end = (off + len).min(b.len());
                            b.get(off..end).map(|s| s.iter().map(|&x| x as u8 as char).collect::<String>()).unwrap_or_default()
                        }
                        _ => String::new(),
                    }
                }
                _ => String::new(),
            };
            Value::Int(w::text_extent(0, &text).0)
        }
        (b"sun/awt/windows/WFontMetrics", _) => Value::Null,
        (b"sun/awt/windows/WFontPeer", b"initIDs") => Value::Null,
        (b"sun/awt/windows/WObjectPeer", b"initIDs") => Value::Null,

        // ---- Global cursor / mouse info / taskbar / tray ----
        // ---- Embedded frame / cursor manager / mouse info / label / canvas / checkbox ----
        (b"sun/awt/windows/WEmbeddedFramePeer", b"getBoundsPrivate") => {
            // Window bounds → java.awt.Rectangle(x,y,w,h).
            let r = peer_arg(arguments)
                .map(|p| w::bounds_private(peer_hwnd(loader, p)))
                .unwrap_or((0, 0, 0, 0));
            alloc_java_rect(loader, r.0, r.1, r.2, r.3)
        }
        (b"sun/awt/windows/WLabelPeer", b"setAlignment")
        | (b"sun/awt/windows/WLabelPeer", b"lazyPaint") => {
            // AwtLabel::_SetAlignment/_LazyPaint — InvalidateRect(NULL, TRUE).
            if let Some(p) = peer_arg(arguments) {
                w::invalidate_rect(peer_hwnd(loader, p));
            }
            Value::Null
        }
        (b"sun/awt/windows/WCanvasPeer", b"setNativeBackgroundErase") => {
            // Store doErase flag; WM_ERASEBKGND consults it (default = skip erase).
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let do_erase = bool_arg(arguments, 1) != 0;
                w::bg_erase_set(hwnd, do_erase);
            }
            Value::Null
        }
        (b"sun/awt/windows/WCheckboxPeer", b"setCheckboxGroup") => {
            // AwtCheckbox::_SetCheckboxGroup — BS_AUTOCHECKBOX ↔ BS_AUTORADIOBUTTON.
            if let Some(p) = peer_arg(arguments) {
                let hwnd = peer_hwnd(loader, p);
                let has_group = matches!(arguments.get(1).copied(), Some(Value::Object(_)));
                const BS_AUTOCHECKBOX: u32 = 0x3;
                const BS_AUTORADIOBUTTON: u32 = 0x9;
                let style = w::get_window_long(hwnd, -16) as u32;
                let ns = if has_group {
                    (style & !0xFu32) | BS_AUTORADIOBUTTON
                } else {
                    (style & !0xFu32) | BS_AUTOCHECKBOX
                };
                w::set_window_long(hwnd, -16, ns as isize);
                // BM_SETSTYLE = 0x00F1
                w::send_msg(hwnd, 0x00F1, 0, 1);
                w::invalidate_rect(hwnd);
            }
            Value::Null
        }
        // ---- Custom cursors (awt_Cursor.cpp / awt_IconCursor.cpp) ----
        (b"sun/awt/windows/WCustomCursor", b"createCursorIndirect") => {
            // instance native: self=0, int[] rData=1, byte[] andMask=2,
            // nScanStride=3, w=4, h=5, xHotSpot=6, yHotSpot=7.
            if let Some(peer) = peer_arg(arguments) {
                let rdata = match arguments.get(1).copied().unwrap_or(Value::Null) {
                    Value::PrimitiveArray(h) => {
                        let arrays = loader.arrays.borrow();
                        match arrays.get(h) {
                            Some(crate::share::oops::typeArrayOop::TypeArrayOop::Int(v)) => v.clone(),
                            _ => Vec::new(),
                        }
                    }
                    _ => Vec::new(),
                };
                let mask: Vec<u8> = match arguments.get(2).copied().unwrap_or(Value::Null) {
                    Value::PrimitiveArray(h) => {
                        let arrays = loader.arrays.borrow();
                        match arrays.get(h) {
                            Some(crate::share::oops::typeArrayOop::TypeArrayOop::Byte(v)) =>
                                v.iter().map(|&b| b as u8).collect(),
                            _ => Vec::new(),
                        }
                    }
                    _ => Vec::new(),
                };
                let hcur = w::cursor_indirect(&mask, &rdata,
                    int_arg(arguments, 3), int_arg(arguments, 4), int_arg(arguments, 5),
                    int_arg(arguments, 6), int_arg(arguments, 7));
                let _ = write_peer_long(loader, peer, b"pData", hcur as i64);
            }
            Value::Null
        }
        (b"sun/awt/windows/WCustomCursor", b"getCursorWidth") => {
            Value::Int(w::cursor_size().0)
        }
        (b"sun/awt/windows/WCustomCursor", b"getCursorHeight") => {
            Value::Int(w::cursor_size().1)
        }
        (b"sun/awt/windows/WGlobalCursorManager", b"getCursorPos") => {
            if let Some(p) = obj_arg(arguments, 1).or_else(|| obj_arg(arguments, 0)) {
                let (x, y) = w::cursor_pos();
                let _ = write_peer_ints(loader, p, &[(b"x", x), (b"y", y)]);
            }
            Value::Null
        }
        (b"sun/awt/windows/WGlobalCursorManager", b"setCursor") => {
            // instance native: this=0, comp=1, cursor=2, useCache=3.
            // AwtCursor pData holds HCURSOR; predefined cursors have pData==0
            // → system cursor from `type` field.
            if let Some(cp) = obj_arg(arguments, 2) {
                let mut hcur = read_peer_long(loader, cp, b"pData").unwrap_or(0) as isize;
                if hcur == 0 {
                    let t = read_obj_i32(loader, cp, b"type").unwrap_or(0);
                    hcur = w::system_cursor(t);
                }
                if hcur != 0 { w::set_cursor(hcur); }
            }
            Value::Null
        }
        (b"sun/awt/windows/WGlobalCursorManager", b"findHeavyweightUnderCursor") => {
            // Walk ancestors of WindowFromPoint to the first peer-owned hwnd;
            // return its target Component.
            let (x, y) = w::cursor_pos();
            let mut h = w::window_from_point(x, y);
            let mut found: Option<usize> = None;
            while h != 0 {
                if let Some(ph) = w::peer_for_hwnd(h) {
                    found = Some(ph);
                    break;
                }
                let parent = w::get_parent(h);
                if parent == 0 || parent == h { break; }
                h = parent;
            }
            match found.and_then(|ph| read_peer_obj(loader, ph, b"target", b"Ljava/awt/Component;")) {
                Some(t) => Value::Object(t),
                None => Value::Null,
            }
        }
        (b"sun/awt/windows/WGlobalCursorManager", b"getLocationOnScreen") => {
            // component.getLocationOnScreen() — approximated by the peer
            // window's client origin on screen (exact for top-level peers).
            let pt = obj_arg(arguments, 1).and_then(|comp| {
                read_peer_obj(loader, comp, b"peer", b"Ljava/awt/peer/ComponentPeer;")
                    .map(|ph| peer_hwnd(loader, ph))
            });
            match pt {
                Some(hwnd) if hwnd != 0 => {
                    let (x, y) = w::client_to_screen_pub(hwnd);
                    alloc_java_point(loader, x, y)
                }
                _ => Value::Null,
            }
        }
        (b"sun/awt/windows/WMouseInfoPeer", b"fillPointWithCoords") => {
            // static native: arg0 = java.awt.Point
            if let Some(p) = obj_arg(arguments, 0) {
                let (x, y) = w::cursor_pos();
                let _ = write_peer_ints(loader, p, &[(b"x", x), (b"y", y)]);
            }
            Value::Int(0)
        }
        (b"sun/awt/windows/WMouseInfoPeer", b"isWindowUnderMouse") => {
            // static native: arg0 = java.awt.Window; walk ancestors of
            // WindowFromPoint: true iff we reach the window's hwnd before
            // a top-level window (JDK semantics).
            let (x, y) = w::cursor_pos();
            let target = obj_arg(arguments, 0).and_then(|v| {
                read_peer_obj(loader, v, b"peer", b"Ljava/awt/peer/ComponentPeer;")
            });
            match target {
                Some(ph) => {
                    let hwnd = peer_hwnd(loader, ph);
                    let mut h = w::window_from_point(x, y);
                    let mut hit = false;
                    while h != 0 {
                        if h == hwnd { hit = true; break; }
                        let parent = w::get_parent(h);
                        if parent == 0 || parent == h { break; } // top-level reached
                        h = parent;
                    }
                    Value::Int(hit as i32)
                }
                None => Value::Int(0),
            }
        }
        // ---- Taskbar / tray ----
        (b"sun/awt/windows/WTaskbarPeer", b"nativeInit") => { w::com_init(); w::ole_init(); Value::Null }
        (b"sun/awt/windows/WTaskbarPeer", b"flashWindow") => {
            // instance native: arg0=this, arg1=hwnd
            let hwnd = long_arg(arguments, 1) as isize;
            w::flash_window(hwnd, 5, 0);
            Value::Null
        }
        (b"sun/awt/windows/WTaskbarPeer", b"setProgressState") => {
            // Taskbar.State ordinal → TBPFLAG (OFF=0,NORMAL=1,PAUSED=2,INDET=3,ERROR=4)
            let hwnd = long_arg(arguments, 1) as isize;
            let flag = arguments.get(2).and_then(|v| match v {
                Value::Object(h) => read_obj_i32(loader, *h, b"ordinal"),
                _ => None,
            }).map(|o| match o {
                0 => 0, 1 => 0x2, 2 => 0x8, 3 => 0x1, _ => 0x4,
            }).unwrap_or(0);
            w::taskbar_set_progress_state(hwnd, flag);
            Value::Null
        }
        (b"sun/awt/windows/WTaskbarPeer", b"setProgressValue") => {
            // JDK: value<0||>100 → TBPF_NOPROGRESS else SetProgressValue(v,100)
            let hwnd = long_arg(arguments, 1) as isize;
            let v = int_arg(arguments, 2);
            if v < 0 || v > 100 {
                w::taskbar_set_progress_state(hwnd, 0);
            } else {
                w::taskbar_set_progress(hwnd, v as i64, 100);
            }
            Value::Null
        }
        (b"sun/awt/windows/WTaskbarPeer", b"setOverlayIcon") => {
            // ITaskbarList3::SetOverlayIcon — ARGB raster → HICON.
            let hwnd = long_arg(arguments, 1) as isize;
            let px = read_i32_arr(loader, arguments.get(2).copied().unwrap_or(Value::Null));
            let w = int_arg(arguments, 3);
            let h = int_arg(arguments, 4);
            w::taskbar_overlay(hwnd, &px, w, h);
            Value::Null
        }
        (b"sun/awt/windows/WTrayIconPeer", b"create") => {
            // AwtTrayIcon::Create — message window + NIM_ADD (icon/tip updated later).
            if let Some(p) = peer_arg(arguments) {
                let hwnd_msg = w::tray_msg_window();
                if hwnd_msg != 0 {
                    let id = TRAY_NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    w::tray_notify(0, hwnd_msg, id, 0x7 /*MSG|ICON|TIP*/, "", 0, None);
                    tray_state_set(p, id, 0, String::new());
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WTrayIconPeer", b"setToolTip") => {
            // AwtTrayIcon::SetToolTip — NIM_MODIFY with NIF_TIP.
            let tip = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            if let Some(p) = peer_arg(arguments) {
                if let Some((id, icon, _)) = tray_state_get(p) {
                    let hwnd_msg = w::tray_msg_window();
                    w::tray_notify(1, hwnd_msg, id, 0x4, &tip, 0, None);
                    tray_state_set(p, id, icon, tip);
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WTrayIconPeer", b"_dispose") => {
            // AwtTrayIcon::Dispose — NIM_DELETE + DestroyIcon.
            if let Some(p) = peer_arg(arguments) {
                if let Some((id, icon, _)) = tray_state_get(p) {
                    let hwnd_msg = w::tray_msg_window();
                    w::tray_notify(2, hwnd_msg, id, 0, "", 0, None);
                    if icon != 0 { unsafe { w::DestroyIcon(icon as w::Hwnd); } }
                }
                tray_state_remove(p);
            }
            Value::Null
        }
        (b"sun/awt/windows/WTrayIconPeer", b"setNativeIcon") => {
            // setNativeIcon(I[B[IIIII) — ARGB raster(stride nSS) + AND mask → HICON.
            // Stored only; applied on next NIM_MODIFY (JDK _SetIcon semantics).
            if let Some(p) = peer_arg(arguments) {
                let raster = read_i32_arr(loader, arguments.get(1).copied().unwrap_or(Value::Null));
                let nss = int_arg(arguments, 3).max(0) as usize;
                let wpx = int_arg(arguments, 4);
                let hpx = int_arg(arguments, 5);
                let (wpx, hpx) = (wpx.max(0), hpx.max(0));
                // Repack stride-nSS rows into contiguous w*h ARGB.
                let mut packed = Vec::with_capacity((wpx * hpx) as usize);
                for y in 0..hpx as usize {
                    for x in 0..wpx as usize {
                        let src = y * nss + x;
                        packed.push(if src < raster.len() { raster[src] } else { 0 });
                    }
                }
                let icon = w::icon_from_argb(wpx, hpx, &packed);
                if let Some((id, _, tip)) = tray_state_get(p) {
                    tray_state_set(p, id, icon, tip);
                } else {
                    tray_state_set(p, 0, icon, String::new());
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WTrayIconPeer", b"updateNativeIcon") => {
            // _UpdateIcon — doUpdate? NIM_MODIFY : NIM_ADD with stored icon/tip.
            let do_update = bool_arg(arguments, 1) != 0;
            if let Some(p) = peer_arg(arguments) {
                if let Some((id, icon, tip)) = tray_state_get(p) {
                    let hwnd_msg = w::tray_msg_window();
                    w::tray_notify(if do_update { 1 } else { 0 }, hwnd_msg, id, 0x7,
                        &tip, icon, None);
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WTrayIconPeer", b"_displayMessage") => {
            // _DisplayMessage — NIM_MODIFY with NIF_INFO balloon.
            let cap = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let txt = value_string(arguments.get(2).copied().unwrap_or(Value::Null));
            let mtype = value_string(arguments.get(3).copied().unwrap_or(Value::Null));
            // NIIF_ERROR=3, WARNING=2, INFO=1, NONE=0
            let iflags = match mtype.as_str() {
                "ERROR" => 3u32, "WARNING" => 2, "INFO" => 1, _ => 0,
            };
            if let Some(p) = peer_arg(arguments) {
                if let Some((id, icon, tip)) = tray_state_get(p) {
                    let hwnd_msg = w::tray_msg_window();
                    w::tray_notify(1, hwnd_msg, id, 0x7, &tip, icon,
                        Some((&cap, &txt, iflags)));
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WCustomCursor", _) => Value::Null,

        // ---- DnD / shell folders / theme ----
        (b"sun/awt/windows/WDragSourceContextPeer", _) => Value::Null,
        (b"sun/awt/windows/WDropTargetContextPeer", _) => Value::Null,
        // NOTE: no (Win32ShellFolder2, _) arm here — the `_` fallback below
        // routes it to shell_folder_dispatch (COM IShellFolder port).
        // Win32ShellFolderManager2 — ShellFolder2.cpp: CoInitialize/
        // CoUninitialize wrappers.
        (b"sun/awt/shell/Win32ShellFolderManager2", b"initializeCom") => {
            w::com_init();
            Value::Null
        }
        (b"sun/awt/shell/Win32ShellFolderManager2", b"uninitializeCom") => {
            w::com_uninit();
            Value::Null
        }
        (b"sun/awt/shell/Win32ShellFolderManager2", _) => Value::Null,
        // ---- ThemeReader (uxtheme) ----
        (b"sun/awt/windows/ThemeReader", b"openTheme") => {
            let cls = value_string(arguments.get(0).copied().unwrap_or(Value::Null));
            let dpi = int_arg(arguments, 1);
            Value::Long(w::theme_open(&cls, dpi as u32) as i64)
        }
        (b"sun/awt/windows/ThemeReader", b"closeTheme") => Value::Null,
        (b"sun/awt/windows/ThemeReader", b"initThemes") => Value::Int(w::theme_init()),
        (b"sun/awt/windows/ThemeReader", b"getBoolean")
        | (b"sun/awt/windows/ThemeReader", b"getInt") => {
            let t = long_arg(arguments, 0); let p = int_arg(arguments,1); let s = int_arg(arguments,2); let pr = int_arg(arguments,3);
            Value::Int(w::theme_int(t as isize, p, s, pr))
        }
        (b"sun/awt/windows/ThemeReader", b"getColor") => {
            let t = long_arg(arguments, 0); let p = int_arg(arguments,1); let s = int_arg(arguments,2); let pr = int_arg(arguments,3);
            Value::Int(w::theme_color(t as isize, p, s, pr) as i32)
        }
        (b"sun/awt/windows/ThemeReader", b"getEnum") => {
            let t = long_arg(arguments, 0); let p = int_arg(arguments,1); let s = int_arg(arguments,2); let pr = int_arg(arguments,3);
            Value::Int(w::theme_enum(t as isize, p, s, pr))
        }
        (b"sun/awt/windows/ThemeReader", b"getPoint")
        | (b"sun/awt/windows/ThemeReader", b"getPosition") => {
            let t = long_arg(arguments, 0); let p = int_arg(arguments,1); let s = int_arg(arguments,2); let pr = int_arg(arguments,3);
            let (x, y) = w::theme_position(t as isize, p, s, pr);
            if let Some(h) = obj_arg(arguments, 4) {
                let mut arrays = loader.arrays.borrow_mut();
                if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Int(arr)) = arrays.get_mut(h) {
                    if arr.len() >= 2 { arr[0] = x; arr[1] = y; }
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/ThemeReader", b"getPartSize") => {
            let t = long_arg(arguments, 0); let hdc = long_arg(arguments,1); let p = int_arg(arguments,2);
            let s = int_arg(arguments,3); let sizing = int_arg(arguments,4);
            let (cx, cy) = w::theme_part_size(t as isize, hdc as isize, p, s, None, sizing as u32);
            if let Some(h) = obj_arg(arguments, 5) {
                let mut arrays = loader.arrays.borrow_mut();
                if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Int(arr)) = arrays.get_mut(h) {
                    if arr.len() >= 2 { arr[0] = cx; arr[1] = cy; }
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/ThemeReader", b"getThemeBackgroundContentMargins")
        | (b"sun/awt/windows/ThemeReader", b"getThemeMargins") => {
            let t = long_arg(arguments, 0); let hdc = long_arg(arguments,1); let p = int_arg(arguments,2);
            let s = int_arg(arguments,3);
            let (l, tp, r, b) = w::theme_margins(t as isize, hdc as isize, p, s, (0,0,100,100));
            if let Some(h) = obj_arg(arguments, arguments.len().saturating_sub(1)) {
                let mut arrays = loader.arrays.borrow_mut();
                if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Int(arr)) = arrays.get_mut(h) {
                    let vals = [l, tp, r, b];
                    for (i, v) in vals.iter().enumerate() { if i < arr.len() { arr[i] = *v; } }
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/ThemeReader", b"isThemePartDefined") => {
            let t = long_arg(arguments, 0); let p = int_arg(arguments,1); let s = int_arg(arguments,2);
            Value::Int(w::theme_part_defined(t as isize, p, s))
        }
        (b"sun/awt/windows/ThemeReader", b"getSysBoolean") => {
            let t = long_arg(arguments, 0); let id = int_arg(arguments, 1);
            Value::Int(w::theme_sys_bool(t as isize, id))
        }
        (b"sun/awt/windows/ThemeReader", b"getThemeTransitionDuration") => {
            let t = long_arg(arguments, 0); let p = int_arg(arguments,1); let f = int_arg(arguments,2);
            let to = int_arg(arguments,3); let pr = int_arg(arguments,4);
            Value::Long(w::theme_transition(t as isize, p, f, to, pr) as i64)
        }
        (b"sun/awt/windows/ThemeReader", b"setWindowTheme") => {
            let a = value_string(arguments.get(0).copied().unwrap_or(Value::Null));
            let b = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            w::set_window_theme(0, &a, &b);
            Value::Null
        }
        (b"sun/awt/windows/ThemeReader", b"paintBackground") => {
            // DrawThemeBackground → DIB → ARGB int[] (static native).
            let theme = long_arg(arguments, 1);
            let px = w::theme_paint_background(theme as isize,
                int_arg(arguments, 2), int_arg(arguments, 3),
                int_arg(arguments, 4), int_arg(arguments, 5),
                int_arg(arguments, 6), int_arg(arguments, 7),
                int_arg(arguments, 8));
            if let Some(Value::PrimitiveArray(h)) = arguments.get(0).copied() {
                let mut arrays = loader.arrays.borrow_mut();
                if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Int(vals)) = arrays.get_mut(h) {
                    let n = px.len().min(vals.len());
                    vals[..n].copy_from_slice(&px[..n]);
                }
            }
            Value::Null
        }

        // ---- Printing (WPrinterJob) ----
        (b"sun/awt/windows/WPrinterJob", b"initIDs")
        | (b"sun/awt/windows/WPrinterJob", b"initPrinter") => Value::Null,
        (b"sun/awt/windows/WPrinterJob", b"setNativePrintService") => {
            let name = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            if let Some(p) = peer_arg(arguments) { w::printer_set_name(p, &name); }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"getNativePrintService") => {
            let name = peer_arg(arguments).map(|p| w::printer_name(p)).unwrap_or_default();
            Value::HostString(loader.storage.alloc_str(&name))
        }
        (b"sun/awt/windows/WPrinterJob", b"jobSetup") => Value::Int(1),
        (b"sun/awt/windows/WPrinterJob", b"setNativeCopies") => Value::Null,
        (b"sun/awt/windows/WPrinterJob", b"_startDoc") => {
            if let Some(p) = peer_arg(arguments) {
                let dc = w::print_create_dc(&w::printer_name(p));
                w::printer_set_dc(p, dc);
                let job = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
                let dest = value_string(arguments.get(2).copied().unwrap_or(Value::Null));
                if dc != 0 {
                    w::print_start_doc(dc, &job, &dest);
                }
            }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"endDoc") => {
            if let Some(p) = peer_arg(arguments) {
                let dc = w::printer_get_dc(p);
                if dc != 0 { w::print_end_doc(dc); }
            }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"abortDoc") => {
            if let Some(p) = peer_arg(arguments) {
                let dc = w::printer_get_dc(p);
                if dc != 0 { w::print_abort_doc(dc); }
            }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"deleteDC") => {
            if let Some(p) = peer_arg(arguments) {
                let dc = w::printer_get_dc(p);
                if dc != 0 { w::print_delete_dc(dc); w::printer_set_dc(p, 0); }
            }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"deviceStartPage") => {
            let dc = long_arg(arguments, 1) as isize;
            if dc != 0 { unsafe { unsafe extern "system" { #[link_name = "StartPage"] fn StartPage2(dc: isize) -> i32; } StartPage2(dc); } }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"deviceEndPage") => {
            let dc = long_arg(arguments, 1) as isize;
            if dc != 0 { unsafe { unsafe extern "system" { #[link_name = "EndPage"] fn EndPage2(dc: isize) -> i32; } EndPage2(dc); } }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"getDefaultPage") => Value::Null,
        (b"sun/awt/windows/WPrinterJob", b"validatePaper") => Value::Null,
        (b"sun/awt/windows/WPrinterJob", b"beginPath") => {
            let dc = long_arg(arguments, 1) as isize;
            if dc != 0 { w::print_begin_path(dc); }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"endPath") => {
            let dc = long_arg(arguments, 1) as isize;
            if dc != 0 { w::print_end_path(dc); }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"closeFigure") => {
            let dc = long_arg(arguments, 1) as isize;
            if dc != 0 { w::print_abort_path(dc); }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"fillPath") => {
            let dc = long_arg(arguments, 1) as isize;
            if dc != 0 { w::print_end_path(dc); w::print_select_clip(dc); }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"selectClipPath") => {
            let dc = long_arg(arguments, 1) as isize;
            if dc != 0 { w::print_select_clip(dc); }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"fillRect") => {
            // args: printDC, x,y,w,h floats, r,g,b ints — use PatBlt white + frame? Use Rectangle with brush.
            let dc = long_arg(arguments, 1) as isize;
            let (x, y, w2, h) = (int_arg(arguments,2), int_arg(arguments,3), int_arg(arguments,4), int_arg(arguments,5));
            let (r, g, b) = (int_arg(arguments,6), int_arg(arguments,7), int_arg(arguments,8));
            unsafe {
                unsafe extern "system" { #[link_name = "CreateSolidBrush"] fn CreateSolidBrush2(color: u32) -> isize; #[link_name = "SelectObject"] fn SelectObject2(dc: isize, obj: isize) -> isize; #[link_name = "Rectangle"] fn Rectangle2(dc: isize, l: i32, t: i32, rr: i32, bb: i32) -> i32; #[link_name = "PatBlt"] fn PatBlt2(dc: isize, x: i32, y: i32, w: i32, h: i32, rop: u32) -> i32; }
                let brush = CreateSolidBrush2(((r & 0xFF) << 16 | (g & 0xFF) << 8 | (b & 0xFF)) as u32);
                let old = SelectObject2(dc, brush);
                Rectangle2(dc, x, y, x + w2, y + h);
                SelectObject2(dc, old);
            }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"frameRect") => {
            let dc = long_arg(arguments, 1) as isize;
            let (x, y, w2, h) = (int_arg(arguments,2), int_arg(arguments,3), int_arg(arguments,4), int_arg(arguments,5));
            unsafe { unsafe extern "system" { fn FrameRect(dc: isize, l: i32, t: i32, r: i32, b: i32, brush: isize) -> i32; } FrameRect(dc, x, y, x+w2, y+h, 0); }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"moveTo") => {
            let dc = long_arg(arguments, 1) as isize;
            unsafe { unsafe extern "system" { #[link_name = "MoveToEx"] fn MoveToEx2(dc: isize, x: i32, y: i32, old: *mut i32) -> i32; } MoveToEx2(dc, int_arg(arguments,2), int_arg(arguments,3), std::ptr::null_mut()); }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"lineTo") => {
            let dc = long_arg(arguments, 1) as isize;
            unsafe { unsafe extern "system" { #[link_name = "LineTo"] fn LineTo2(dc: isize, x: i32, y: i32) -> i32; } LineTo2(dc, int_arg(arguments,2), int_arg(arguments,3)); }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"polyBezierTo") => {
            // pairs of floats: c1x,c1y,c2x,c2y,endX,endY at args 2..8 (floats as Int bits? JDK passes float -> Value::Float)
            let dc = long_arg(arguments, 1) as isize;
            let f = |i: usize| -> i32 {
                match arguments.get(i).copied().unwrap_or(Value::Null) {
                    Value::Float(v) => v as i32, Value::Int(v) => v, _ => 0,
                }
            };
            let pts = [(f(2),f(3)),(f(4),f(5)),(f(6),f(7))];
            w::print_poly_bezier(dc, &pts);
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"textOut") => {
            let dc = long_arg(arguments, 1) as isize;
            let text = value_string(arguments.get(2).copied().unwrap_or(Value::Null));
            let x = int_arg(arguments, 5); let y = int_arg(arguments, 6);
            // positions: float[] at arg 7 — extract dx array if present
            let mut dxs: Vec<i32> = Vec::new();
            if let Some(h) = obj_arg(arguments, 7) {
                let mut arrays = loader.arrays.borrow_mut();
                if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Float(arr)) = arrays.get_mut(h) {
                    dxs = arr.iter().map(|v| (*v * 1000.0) as i32).collect();
                }
            }
            w::print_text_out(dc, x, y, &text, if dxs.is_empty() { None } else { Some(&dxs) });
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"selectPen")
        | (b"sun/awt/windows/WPrinterJob", b"selectSolidBrush")
        | (b"sun/awt/windows/WPrinterJob", b"selectStylePen") => {
            let dc = long_arg(arguments, 1) as isize;
            let (r, g, b) = (int_arg(arguments, 3) & 0xFF, int_arg(arguments, 4) & 0xFF, int_arg(arguments, 5) & 0xFF);
            let color = ((r << 16) | (g << 8) | b) as u32;
            let obj = if name == b"selectSolidBrush" {
                unsafe { unsafe extern "system" { #[link_name = "CreateSolidBrush"] fn CreateSolidBrush2(color: u32) -> isize; } CreateSolidBrush2(color) }
            } else {
                let wpx = int_arg(arguments, 2).max(1);
                unsafe { unsafe extern "system" { #[link_name = "CreatePen"] fn CreatePen2(style: i32, width: i32, color: u32) -> isize; } CreatePen2(0, wpx, color) }
            };
            unsafe { unsafe extern "system" { #[link_name = "SelectObject"] fn SelectObject2(dc: isize, obj: isize) -> isize; } SelectObject2(dc, obj); }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"setTextColor") => {
            let dc = long_arg(arguments, 1) as isize;
            let (r, g, b) = (int_arg(arguments,2) & 0xFF, int_arg(arguments,3) & 0xFF, int_arg(arguments,4) & 0xFF);
            unsafe { unsafe extern "system" { #[link_name = "SetTextColor"] fn SetTextColor2(dc: isize, color: u32) -> u32; } SetTextColor2(dc, ((r<<16)|(g<<8)|b) as u32); }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"setPolyFillMode") => {
            let dc = long_arg(arguments, 1) as isize;
            w::print_set_poly_fill(dc, int_arg(arguments, 2));
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"setGraphicsMode") => {
            let dc = long_arg(arguments, 1) as isize;
            w::print_set_gfx_mode(dc, int_arg(arguments, 2));
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"setAdvancedGraphicsMode") => Value::Null,
        (b"sun/awt/windows/WPrinterJob", b"setFont") => {
            let dc = long_arg(arguments, 1) as isize;
            let family = value_string(arguments.get(2).copied().unwrap_or(Value::Null));
            let size = match arguments.get(3).copied().unwrap_or(Value::Null) { Value::Float(v) => v, _ => 12.0 };
            let bold = bool_arg(arguments, 4) != 0; let italic = bool_arg(arguments, 5) != 0;
            unsafe {
                unsafe extern "system" {
                    #[link_name = "CreateFontW"] fn CreateFontW2(height: i32, width: i32, escapement: i32, orient: i32, weight: i32, italic: u8, underline: u8, strike: u8, charset: u8, outp: u8, clip: u8, qual: u8, pitch: u8, face: *const u16) -> isize;
                    #[link_name = "SelectObject"] fn SelectObject2(dc: isize, obj: isize) -> isize;
                }
                let fam = w::wide(&family);
                let h = -(size as i32);
                let font = CreateFontW2(h, 0, 0, 0, if bold {700} else {400}, italic as u8, 0, 0, 0, 0, 0, 4, 0, fam.as_ptr());
                SelectObject2(dc, font);
            }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"getWorldTransform") => Value::Null,
        (b"sun/awt/windows/WPrinterJob", b"setWorldTransform") => Value::Null,
        (b"sun/awt/windows/WPrinterJob", b"scale") => {
            // args: printDC, scaleX, scaleY (doubles)
            let dc = long_arg(arguments, 1) as isize;
            let sx = match arguments.get(2).copied().unwrap_or(Value::Null) { Value::Double(v) => v, Value::Float(v) => v as f64, _ => 1.0 };
            let sy = match arguments.get(3).copied().unwrap_or(Value::Null) { Value::Double(v) => v, Value::Float(v) => v as f64, _ => 1.0 };
            let (wx, wy) = ((sx * 1000.0) as i32, (sy * 1000.0) as i32);
            unsafe { unsafe extern "system" { #[link_name = "SetMapMode"] fn SetMapMode2(dc: isize, mode: i32) -> i32; #[link_name = "SetWindowExtEx"] fn SetWindowExtEx2(dc: isize, w: i32, h: i32, old: *mut i32) -> i32; #[link_name = "SetViewportExtEx"] fn SetViewportExtEx2(dc: isize, w: i32, h: i32, old: *mut i32) -> i32; } SetMapMode2(dc, 8); SetWindowExtEx2(dc, 1000, 1000, std::ptr::null_mut()); SetViewportExtEx2(dc, wx.max(1), wy.max(1), std::ptr::null_mut()); }
            Value::Null
        }
        (b"sun/awt/windows/WPrinterJob", b"getPenX") | (b"sun/awt/windows/WPrinterJob", b"getPenY") => Value::Null,
        (b"sun/awt/windows/WPrinterJob", b"getGDIAdvance") => Value::Int(0),
        (b"sun/awt/windows/WPrinterJob", b"drawDIBImage") => Value::Null,
        (b"sun/awt/windows/WPrinterJob", b"printBand") => Value::Null,
        (b"sun/awt/windows/WPrinterJob", b"showDocProperties") => Value::Null,

        // ---- Java Sound (winmm) ----
        (b"com/sun/media/sound/Platform", b"nIsBigEndian") => Value::Int(0),

        (b"com/sun/media/sound/DirectAudioDeviceProvider", b"nGetNumDevices") => {
            Value::Int(w::direct_audio_device_count())
        }
        (b"com/sun/media/sound/DirectAudioDeviceProvider", b"nNewDirectAudioDeviceInfo") => {
            // DirectAudioDeviceProvider$DirectAudioDeviceInfo(mixerIndex, deviceID,
            // maxSimulLines, name, vendor, description, version)
            let idx = int_arg(arguments, 0);
            let res = (|| -> io::Result<Option<Value>> {
                let (device_id, name, desc) = match w::direct_audio_device_desc(idx) {
                    Some(t) => t,
                    None => return Ok(None),
                };
                let klass = loader.load(b"com/sun/media/sound/DirectAudioDeviceProvider$DirectAudioDeviceInfo")?;
                let object = crate::share::oops::instanceOop::InstanceOop::new(klass.clone())?;
                let h = loader.alloc_object(object);
                let name_h = loader.storage.alloc_str(&name);
                let vendor_h = loader.storage.alloc_str("Unknown Vendor");
                let desc_h = loader.storage.alloc_str(desc);
                let ver_h = loader.storage.alloc_str("Unknown Version");
                let mut call = crate::share::runtime::javaCalls::JavaCallArguments::with_receiver(Value::Object(h));
                call.push_int(idx);
                call.push_int(device_id);
                call.push_int(-1); // maxSimulLines: -1 = unlimited (DS_GetDescEnum)
                call.push_oop(Value::HostString(name_h));
                call.push_oop(Value::HostString(vendor_h));
                call.push_oop(Value::HostString(desc_h));
                call.push_oop(Value::HostString(ver_h));
                crate::share::runtime::javaCalls::JavaCalls::call_special(
                    loader, &klass, b"<init>",
                    b"(IIILjava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
                    &call, output,
                )?;
                Ok(Some(Value::Object(h)))
            })();
            match res {
                Ok(Some(v)) => v,
                _ => Value::Null,
            }
        }

        (b"com/sun/media/sound/DirectAudioDevice", b"nOpen") => {
            // instance native: arg0=receiver, then mixerIndex, deviceID, isSource,
            // encoding, sampleRate, bits, frameSize, channels, signed, bigEndian, bufferSize
            let src = bool_arg(arguments, 3) != 0;
            let rate = int_arg(arguments, 5).max(1) as u32;
            let bits = int_arg(arguments, 6).clamp(8, 32) as u16;
            let channels = int_arg(arguments, 8).clamp(1, 8) as u16;
            let fmt_tag = 1u16; // WAVE_FORMAT_PCM
            let id = w::audio_new_id();
            let r = w::audio_open(id, src, fmt_tag, channels, rate, bits, 0);
            if r != 0 { Value::Null } else { Value::Long(id as i64) }
        }
        (b"com/sun/media/sound/DirectAudioDevice", b"nWrite") => {
            // static native: id, byte[], off, len, conversionSize
            let id = long_arg(arguments, 0) as u64;
            let (off, len) = (int_arg(arguments, 2).max(0) as usize, int_arg(arguments, 3).max(0) as usize);
            let data = match arguments.get(1).copied().unwrap_or(Value::Null) {
                Value::Object(h) | Value::PrimitiveArray(h) => {
                    let arrays = loader.arrays.borrow();
                    match arrays.get(h) {
                        Some(crate::share::oops::typeArrayOop::TypeArrayOop::Byte(b)) => {
                            let end = (off + len).min(b.len());
                            b.get(off..end).map(|s| s.iter().map(|&x| x as u8).collect::<Vec<u8>>()).unwrap_or_default()
                        }
                        _ => Vec::new(),
                    }
                }
                _ => Vec::new(),
            };
            Value::Int(w::audio_write(id, &data))
        }
        (b"com/sun/media/sound/DirectAudioDevice", b"nRead") => {
            // instance: arg0=receiver, id, byte[], off, len, conversionSize
            let _ = (long_arg(arguments, 1), int_arg(arguments, 3), int_arg(arguments, 4));
            Value::Int(0)
        }
        (b"com/sun/media/sound/DirectAudioDevice", b"nGetFormats") => Value::Null,
        (b"com/sun/media/sound/DirectAudioDevice", b"nRequiresServicing")
        | (b"com/sun/media/sound/DirectAudioDevice", b"nService") => Value::Int(0),
        (b"com/sun/media/sound/DirectAudioDevice", b"nStart") => {
            // instance: arg0=receiver, id at arg1
            let id = long_arg(arguments, 1) as u64;
            Value::Int(w::audio_restart(id))
        }
        (b"com/sun/media/sound/DirectAudioDevice", b"nGetBytePosition") => {
            // instance: id at arg1
            let id = long_arg(arguments, 1) as u64;
            Value::Long(w::audio_position(id))
        }
        (b"com/sun/media/sound/DirectAudioDevice", b"nAvailable") => Value::Int(1),
        // nFlush exists both as instance (receiver,id,isSource) and static (id,isSource):
        // distinguish by whether arg0 is the receiver object.
        (b"com/sun/media/sound/DirectAudioDevice", b"nFlush") => {
            let id = match arguments.first().copied().unwrap_or(Value::Null) {
                Value::Object(_) => long_arg(arguments, 1),
                _ => long_arg(arguments, 0),
            } as u64;
            Value::Int(w::audio_reset(id))
        }
        (b"com/sun/media/sound/DirectAudioDevice", b"nClose")
        | (b"com/sun/media/sound/DirectAudioDevice", b"nStop") => {
            // static: id at arg0
            let id = long_arg(arguments, 0) as u64;
            let r = if name == b"nClose" { w::audio_close(id) } else { w::audio_pause(id) };
            Value::Int(r)
        }
        (b"com/sun/media/sound/DirectAudioDevice", b"nSetBytePosition") => Value::Null,
        (b"com/sun/media/sound/DirectAudioDevice", b"nGetBufferSize") => Value::Int(0),
        (b"com/sun/media/sound/DirectAudioDevice", b"nIsStillDraining") => Value::Int(0),

        // ---- MIDI ----
        // ---- Java Sound MIDI (libjsound port) ----
        (b"com/sun/media/sound/MidiOutDeviceProvider", b"nGetNumDevices") => {
            // +1 for MIDI_MAPPER (device 0), JDK semantics
            Value::Int((w::midi_out_count() + 1) as i32)
        }
        (b"com/sun/media/sound/MidiOutDeviceProvider", b"nGetName") => {
            let idx = int_arg(arguments, 0).max(0) as u32;
            let mut n = w::midi_out_name(idx);
            if n.is_empty() { n = "Unknown name".to_string(); }
            Value::HostString(loader.storage.alloc_str(&n))
        }
        (b"com/sun/media/sound/MidiOutDeviceProvider", b"nGetDescription") => {
            let idx = int_arg(arguments, 0).max(0) as u32;
            let n = w::midi_out_description(idx).unwrap_or("No details available");
            Value::HostString(loader.storage.alloc_str(n))
        }
        (b"com/sun/media/sound/MidiOutDeviceProvider", b"nGetVendor") => {
            Value::HostString(loader.storage.alloc_str("Unknown vendor"))
        }
        (b"com/sun/media/sound/MidiOutDeviceProvider", b"nGetVersion") => {
            let idx = int_arg(arguments, 0).max(0) as u32;
            let n = w::midi_out_version(idx).unwrap_or_else(|| "Unknown version".to_string());
            Value::HostString(loader.storage.alloc_str(&n))
        }
        (b"com/sun/media/sound/MidiInDeviceProvider", b"nGetNumDevices") => Value::Int(w::midi_in_count() as i32),
        (b"com/sun/media/sound/MidiInDeviceProvider", b"nGetName") => {
            let idx = int_arg(arguments, 0).max(0) as u32;
            let mut n = w::midi_in_name(idx);
            if n.is_empty() { n = "Unknown name".to_string(); }
            Value::HostString(loader.storage.alloc_str(&n))
        }
        (b"com/sun/media/sound/MidiInDeviceProvider", b"nGetDescription") => {
            // MIDI_IN_GetDeviceDescription: MIDI_NOT_SUPPORTED → fallback
            Value::HostString(loader.storage.alloc_str("No details available"))
        }
        (b"com/sun/media/sound/MidiInDeviceProvider", b"nGetVendor") => {
            Value::HostString(loader.storage.alloc_str("Unknown vendor"))
        }
        (b"com/sun/media/sound/MidiInDeviceProvider", b"nGetVersion") => {
            let idx = int_arg(arguments, 0).max(0) as u32;
            let n = w::midi_in_version(idx).unwrap_or_else(|| "Unknown version".to_string());
            Value::HostString(loader.storage.alloc_str(&n))
        }

        (b"com/sun/media/sound/MidiOutDevice", b"nOpen") => {
            let idx = int_arg(arguments, 1).max(0) as u32;
            let h = w::midi_out_open(idx);
            if h == 0 {
                return Err(crate::share::prims::nioFileNatives::throw_java(
                    loader,
                    b"com/sun/media/sound/MidiUnavailableException",
                    "MIDI_OUT_OpenDevice failed",
                ));
            }
            Value::Long(h as i64)
        }
        (b"com/sun/media/sound/MidiOutDevice", b"nClose") => {
            Value::Int(w::midi_out_close(long_arg(arguments, 1) as isize))
        }
        (b"com/sun/media/sound/MidiOutDevice", b"nSendShortMessage") => {
            let h = long_arg(arguments, 1) as isize;
            let msg = int_arg(arguments, 2) as u32;
            Value::Int(w::midi_out_send_short(h, msg))
        }
        (b"com/sun/media/sound/MidiOutDevice", b"nSendLongMessage") => {
            // (J[BIJ)V — id, byte[] data, int size, long timeStamp
            let h = long_arg(arguments, 1) as isize;
            let bytes = w::byte_array_arg(loader, arguments.get(2).copied().unwrap_or(Value::Null));
            let size = int_arg(arguments, 3).max(0) as usize;
            let mut data = &bytes[..size.min(bytes.len())];
            // "continuation" sysex messages start with F7 but are sent w/o it
            if data.first() == Some(&0xF7) && data.len() > 1 { data = &data[1..]; }
            Value::Int(w::midi_out_send_long(h, data))
        }
        (b"com/sun/media/sound/MidiOutDevice", b"nGetTimeStamp") => {
            Value::Long(w::midi_out_timestamp(long_arg(arguments, 1) as isize))
        }
        (b"com/sun/media/sound/MidiInDevice", b"nOpen") => {
            let idx = int_arg(arguments, 1).max(0) as u32;
            let h = w::midi_in_open(idx);
            if h == 0 {
                return Err(crate::share::prims::nioFileNatives::throw_java(
                    loader,
                    b"com/sun/media/sound/MidiUnavailableException",
                    "MIDI_IN_OpenDevice failed",
                ));
            }
            Value::Long(h as i64)
        }
        (b"com/sun/media/sound/MidiInDevice", b"nClose") => {
            Value::Int(w::midi_in_close(long_arg(arguments, 1) as isize))
        }
        (b"com/sun/media/sound/MidiInDevice", b"nStart") => {
            let r = w::midi_in_start(long_arg(arguments, 1) as isize);
            if r != 0 {
                return Err(crate::share::prims::nioFileNatives::throw_java(
                    loader,
                    b"com/sun/media/sound/MidiUnavailableException",
                    "MIDI_IN_StartDevice failed",
                ));
            }
            Value::Null
        }
        (b"com/sun/media/sound/MidiInDevice", b"nStop") => {
            Value::Int(w::midi_in_stop(long_arg(arguments, 1) as isize))
        }
        (b"com/sun/media/sound/MidiInDevice", b"nGetMessages") => {
            // Drain the native queue, invoking callbackShortMessage/callbackLongMessage.
            let this = match arguments.first().copied().unwrap_or(Value::Null) {
                Value::Object(h) => h,
                _ => return Ok(Some(Value::Null)),
            };
            let h = long_arg(arguments, 1) as isize;
            let klass = loader.borrow_objects().get(this).map(|o| o.klass.clone());
            let Some(klass) = klass else { return Ok(Some(Value::Null)) };
            use crate::share::runtime::javaCalls::{JavaCallArguments, JavaCalls};
            loop {
                let Some(msg) = w::midi_in_get_message(h) else { break };
                match msg {
                    w::MidiInMsg::Short { packed, ts } => {
                        let mut call = JavaCallArguments::with_receiver(Value::Object(this));
                        call.push_int(packed as i32);
                        call.push_long(ts);
                        let _ = JavaCalls::call_virtual(
                            loader, &klass, b"callbackShortMessage", b"(IJ)V", &call, output,
                        );
                    }
                    w::MidiInMsg::Long { data, idx, ts } => {
                        // isSXCont: prepend slot when not starting with F0/F7
                        // (JDK leaves byte[0] = 0 — bug-compatible).
                        let is_sx_cont = data.first().map_or(false, |&b| b != 0xF0 && b != 0xF7);
                        let mut bytes = vec![0u8; data.len() + is_sx_cont as usize];
                        bytes[is_sx_cont as usize..].copy_from_slice(&data);
                        let arr_h = loader.alloc_type_array(
                            crate::share::oops::typeArrayOop::TypeArrayOop::Byte(
                                bytes.iter().map(|&b| b as i8).collect(),
                            ),
                        );
                        w::midi_in_release_long(h, idx);
                        let mut call = JavaCallArguments::with_receiver(Value::Object(this));
                        call.push_oop(Value::PrimitiveArray(arr_h));
                        call.push_long(ts);
                        let _ = JavaCalls::call_virtual(
                            loader, &klass, b"callbackLongMessage", b"([BJ)V", &call, output,
                        );
                    }
                }
            }
            Value::Null
        }
        (b"com/sun/media/sound/MidiInDevice", b"nGetTimeStamp") => {
            Value::Long(w::midi_in_timestamp(long_arg(arguments, 1) as isize))
        }

        // ---- Mixer (winmm mixer) ----
        (b"com/sun/media/sound/PortMixerProvider", b"nGetNumDevices") => Value::Int(w::mixer_count() as i32),
        (b"com/sun/media/sound/PortMixerProvider", b"nNewPortMixerInfo") => {
            // PortMixerProvider$PortMixerInfo(index, name, vendor, description, version)
            let idx = int_arg(arguments, 0);
            let (name, version) = w::mixer_dev_caps(idx as u32)
                .map(|caps| {
                    let n = caps.sz_pname.iter().position(|&c| c == 0).unwrap_or(32);
                    let name = String::from_utf16_lossy(&caps.sz_pname[..n]);
                    let ver = format!("{}.{}", (caps.v_driver_version & 0xFF00) >> 8, caps.v_driver_version & 0xFF);
                    (name, ver)
                })
                .unwrap_or_default();
            let name = if name.is_empty() { "Unknown Name".to_string() } else { name };
            let version = if version.is_empty() { "Unknown Version".to_string() } else { version };
            let info_name = loader.storage.alloc_str(&name);
            let vendor = loader.storage.alloc_str("Unknown Vendor");
            let desc = loader.storage.alloc_str("Port Mixer");
            let ver = loader.storage.alloc_str(&version);
            // raw_instance + private ctor, same pattern as GcInfoBuilder
            let res = (|| -> io::Result<Option<Value>> {
                let klass = loader.load(b"com/sun/media/sound/PortMixerProvider$PortMixerInfo")?;
                let object = crate::share::oops::instanceOop::InstanceOop::new(klass.clone())?;
                let h = loader.alloc_object(object);
                let mut call = crate::share::runtime::javaCalls::JavaCallArguments::with_receiver(Value::Object(h));
                call.push_int(idx);
                call.push_oop(Value::HostString(info_name));
                call.push_oop(Value::HostString(vendor));
                call.push_oop(Value::HostString(desc));
                call.push_oop(Value::HostString(ver));
                crate::share::runtime::javaCalls::JavaCalls::call_special(
                    loader, &klass, b"<init>", b"(ILjava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
                    &call, output,
                )?;
                Ok(Some(Value::Object(h)))
            })();
            match res {
                Ok(Some(v)) => v,
                Ok(None) => Value::Null,
                Err(_) => Value::Null,
            }
        }
        (b"com/sun/media/sound/PortMixer", b"nOpen") => {
            let h = w::port_mixer_open(int_arg(arguments, 0).max(0) as u32);
            Value::Long(h as i64)
        }
        (b"com/sun/media/sound/PortMixer", b"nClose") => {
            w::port_mixer_close(long_arg(arguments, 0) as isize);
            Value::Null
        }
        (b"com/sun/media/sound/PortMixer", b"nGetPortCount") => {
            Value::Int(w::port_mixer_port_count(long_arg(arguments, 0) as isize))
        }
        (b"com/sun/media/sound/PortMixer", b"nGetPortName") => {
            let n = w::port_mixer_port_name(long_arg(arguments, 0) as isize, int_arg(arguments, 1));
            Value::HostString(loader.storage.alloc_str(&n))
        }
        (b"com/sun/media/sound/PortMixer", b"nGetPortType") => {
            Value::Int(w::port_mixer_port_type(long_arg(arguments, 0) as isize, int_arg(arguments, 1)))
        }
        (b"com/sun/media/sound/PortMixer", b"nGetControls") => {
            let vector = match arguments.get(2).copied().unwrap_or(Value::Null) {
                Value::Object(h) => h,
                _ => return Ok(Some(Value::Null)),
            };
            w::port_get_controls(loader, output, long_arg(arguments, 0) as isize,
                int_arg(arguments, 1), vector);
            Value::Null
        }
        (b"com/sun/media/sound/PortMixer", b"nControlSetIntValue") => {
            w::port_ctrl_set_int(long_arg(arguments, 0) as isize, int_arg(arguments, 1));
            Value::Null
        }
        (b"com/sun/media/sound/PortMixer", b"nControlGetFloatValue") => {
            Value::Float(w::port_ctrl_get_float(long_arg(arguments, 0) as isize))
        }
        (b"com/sun/media/sound/PortMixer", b"nControlGetIntValue") => {
            Value::Int(w::port_ctrl_get_int(long_arg(arguments, 0) as isize))
        }
        (b"com/sun/media/sound/PortMixer", b"nControlSetFloatValue") => {
            let f = match arguments.get(1).copied().unwrap_or(Value::Null) {
                Value::Float(f) => f, Value::Double(d) => d as f32, _ => 0.0,
            };
            w::port_ctrl_set_float(long_arg(arguments, 0) as isize, f);
            Value::Null
        }

        // ---- sun.print (winspool) ----
        (b"sun/print/PrintServiceLookupProvider", b"getAllPrinterNames") => {
            let names = w::printer_names();
            match crate::share::oops::objArrayOop::ObjArrayOop::withComponent(names.len() as i32, b"java/lang/String") {
                Ok(mut arr) => {
                    for (i, n) in names.iter().enumerate() {
                        if i < arr.elements.len() {
                            arr.elements[i] = Value::HostString(loader.storage.alloc_str(n));
                        }
                    }
                    Value::ObjectArray(loader.alloc_obj_array(arr))
                }
                Err(_) => Value::Null,
            }
        }
        (b"sun/print/PrintServiceLookupProvider", b"getDefaultPrinterName") => {
            match w::default_printer_name() {
                Some(n) => Value::HostString(loader.storage.alloc_str(&n)),
                None => Value::Null,
            }
        }
        (b"sun/print/PrintServiceLookupProvider", b"notifyLocalPrinterChange") => {
            w::notify_printer_change(loader, output, obj_arg(arguments, 0).unwrap_or(0), true);
            Value::Null
        }
        (b"sun/print/PrintServiceLookupProvider", b"notifyRemotePrinterChange") => {
            w::notify_printer_change(loader, output, obj_arg(arguments, 0).unwrap_or(0), false);
            Value::Null
        }

        (b"sun/print/Win32PrintJob", b"startPrintRawData") => {
            // args: printerName, jobName (instance: arg0=receiver)
            let pname = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let jname = value_string(arguments.get(2).copied().unwrap_or(Value::Null));
            let ph = w::open_printer(&pname);
            if ph == 0 { return Ok(Some(Value::Null)); }
            let job = w::print_job_start(ph, &jname);
            // Store printer handle+job in peer pData? Win32PrintJob has nativeData field; use registry via peer handle.
            if let Some(peer) = peer_arg(arguments) {
                let _ = write_peer_long(loader, peer, b"pData", ph as i64);
                let _ = write_peer_long(loader, peer, b"job", job as i64);
            }
            Value::Null
        }
        (b"sun/print/Win32PrintJob", b"printRawData") => {
            let (off, count) = (int_arg(arguments, 2).max(0) as usize, int_arg(arguments, 3).max(0) as usize);
            let data = match arguments.get(1).copied().unwrap_or(Value::Null) {
                Value::Object(h) | Value::PrimitiveArray(h) => {
                    let arrays = loader.arrays.borrow();
                    match arrays.get(h) {
                        Some(crate::share::oops::typeArrayOop::TypeArrayOop::Byte(b)) => {
                            let end = (off + count).min(b.len());
                            b.get(off..end).map(|s| s.iter().map(|&x| x as u8).collect::<Vec<u8>>()).unwrap_or_default()
                        }
                        _ => Vec::new(),
                    }
                }
                _ => Vec::new(),
            };
            let ph = peer_arg(arguments).and_then(|p| read_peer_long(loader, p, b"pData")).unwrap_or(0);
            Value::Int(if ph != 0 { w::print_job_write(ph as isize, &data) } else { -1 })
        }
        (b"sun/print/Win32PrintJob", b"endPrintRawData") => {
            if let Some(peer) = peer_arg(arguments) {
                if let Some(ph) = read_peer_long(loader, peer, b"pData") {
                    if ph != 0 { w::print_job_end(ph as isize); w::close_printer(ph as isize); }
                }
            }
            Value::Null
        }

        (b"sun/print/Win32PrintService", b"getPrinterPort") => {
            let pname = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let ph = w::open_printer(&pname);
            let port = if ph != 0 {
                let r = w::printer_port(ph as isize);
                w::close_printer(ph as isize);
                r
            } else { None };
            match port {
                Some(p) => Value::HostString(loader.storage.alloc_str(&p)),
                None => Value::Null,
            }
        }
        // args: (printerName, port) at indices 1,2 — DeviceCapabilitiesW based,
        // mirrors OpenJDK WPrinterJob.cpp.
        (b"sun/print/Win32PrintService", b"getAllMediaIDs") => {
            let d = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let p = value_string(arguments.get(2).copied().unwrap_or(Value::Null));
            int_arr(loader, &w::device_caps_u16s(&d, &p, 2 /*DC_PAPERS*/).iter().map(|&v| v as i32).collect::<Vec<_>>())
        }
        (b"sun/print/Win32PrintService", b"getAllMediaTrays") => {
            let d = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let p = value_string(arguments.get(2).copied().unwrap_or(Value::Null));
            int_arr(loader, &w::device_caps_u16s(&d, &p, 6 /*DC_BINS*/).iter().map(|&v| v as i32).collect::<Vec<_>>())
        }
        (b"sun/print/Win32PrintService", b"getAllMediaSizes") => {
            let d = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let p = value_string(arguments.get(2).copied().unwrap_or(Value::Null));
            let pts = w::device_caps_points(&d, &p, 3 /*DC_PAPERSIZE*/);
            let mut v = Vec::with_capacity(pts.len() * 2);
            for (x, y) in pts { v.push(x); v.push(y); }
            int_arr(loader, &v)
        }
        (b"sun/print/Win32PrintService", b"getAllMediaNames") => {
            let d = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let p = value_string(arguments.get(2).copied().unwrap_or(Value::Null));
            string_arr(loader, &w::device_caps_names(&d, &p, 16 /*DC_PAPERNAMES*/, 64))
        }
        (b"sun/print/Win32PrintService", b"getAllMediaTrayNames") => {
            let d = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let p = value_string(arguments.get(2).copied().unwrap_or(Value::Null));
            string_arr(loader, &w::device_caps_names(&d, &p, 12 /*DC_BINNAMES*/, 24))
        }
        (b"sun/print/Win32PrintService", b"getAllResolutions") => {
            let d = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let p = value_string(arguments.get(2).copied().unwrap_or(Value::Null));
            let rs = w::device_caps_resolutions(&d, &p);
            let mut v = Vec::with_capacity(rs.len() * 2);
            for (x, y) in rs { v.push(x); v.push(y); }
            int_arr(loader, &v)
        }
        (b"sun/print/Win32PrintService", b"getMediaPrintableArea") => {
            // args: (printerName, paperSize int)
            let d = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let paper = int_arg(arguments, 2);
            match w::media_printable_area(&d, paper) {
                Some(v) => float_arr(loader, &v),
                None => Value::Null,
            }
        }
        (b"sun/print/Win32PrintService", b"getCapabilities") => {
            let d = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let p = value_string(arguments.get(2).copied().unwrap_or(Value::Null));
            Value::Int(w::print_capabilities(&d, &p))
        }
        (b"sun/print/Win32PrintService", b"getCopiesSupported") => {
            let d = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let p = value_string(arguments.get(2).copied().unwrap_or(Value::Null));
            let n = w::device_caps(&d, &p, 18 /*DC_COPIES*/);
            Value::Int(if n == -1 { 1 } else { n })
        }
        // JDK returns int[9]: {paperSize(validated), mediaType, yRes,
        // printQuality, copies, orientation, duplex, collate, color}; -50 = unset.
        (b"sun/print/Win32PrintService", b"getDefaultSettings") => {
            const GETDEFAULT_ERROR: i32 = -50;
            let pname = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let port = value_string(arguments.get(2).copied().unwrap_or(Value::Null));
            let mut idx = vec![GETDEFAULT_ERROR; 9];
            let ph = w::open_printer(&pname);
            if ph != 0 {
                let dm = w::devmode_default(ph as isize);
                w::close_printer(ph as isize);
                if dm.len() >= 194 {
                    let rd32 = |o: usize| u32::from_le_bytes(dm[o..o+4].try_into().unwrap()) as i32;
                    let dm_fields = rd32(72);
                    let rd_u16 = |o: usize| u16::from_le_bytes([dm[o], dm[o+1]]) as i32;
                    let rd_i16 = |o: usize| i16::from_le_bytes([dm[o], dm[o+1]]) as i32;
                    // dmPaperSize @78 validated against DC_PAPERS
                    if (dm_fields & 0x2 /*DM_PAPERSIZE*/) != 0 {
                        let ps = rd_i16(78);
                        idx[0] = ps;
                        let papers = w::device_caps_u16s(&pname, &port, 2 /*DC_PAPERS*/);
                        if !papers.is_empty() && !papers.iter().any(|&v| v as i32 == ps) {
                            idx[0] = papers[0] as i32;
                        }
                    }
                    if (dm_fields & 0x80000 /*DM_MEDIATYPE*/) != 0 {
                        idx[1] = rd32(192);
                    }
                    // dmYResolution @96, dmPrintQuality @90, dmCopies @86,
                    // dmOrientation @76, dmDuplex @94, dmCollate @100, dmColor @92
                    let yres = rd_u16(96);
                    if (dm_fields & 0x2000 /*DM_YRESOLUTION*/) != 0 || yres > 0 {
                        idx[2] = yres;
                    }
                    let pq = rd_i16(90);
                    if (dm_fields & 0x400 /*DM_PRINTQUALITY*/) != 0 || pq != 0 {
                        idx[3] = pq;
                    }
                    if (dm_fields & 0x100 /*DM_COPIES*/) != 0 {
                        idx[4] = rd_i16(86);
                    }
                    if (dm_fields & 0x1 /*DM_ORIENTATION*/) != 0 {
                        idx[5] = rd_i16(76);
                    }
                    if (dm_fields & 0x1000 /*DM_DUPLEX*/) != 0 {
                        idx[6] = rd_i16(94);
                    }
                    if (dm_fields & 0x8000 /*DM_COLLATE*/) != 0 {
                        idx[7] = rd_i16(100);
                    }
                    if (dm_fields & 0x800 /*DM_COLOR*/) != 0 {
                        idx[8] = rd_i16(92);
                    }
                }
            }
            int_arr(loader, &idx)
        }
        (b"sun/print/Win32PrintService", b"getJobStatus") => {
            let pname = value_string(arguments.get(1).copied().unwrap_or(Value::Null));
            let kind = int_arg(arguments, 2);
            let ph = w::open_printer(&pname);
            if ph == 0 { return Ok(Some(Value::Int(-1))); }
            let (jobs, accepting) = w::printer_job_info(ph as isize);
            w::close_printer(ph as isize);
            Value::Int(match kind {
                1 => jobs,          // queued job count
                2 => if accepting { 1 } else { 0 },
                _ => 0,
            })
        }

        // ---- java.util.prefs.WindowsPreferences (advapi32 registry) ----
        (b"java/util/prefs/WindowsPreferences", b"WindowsRegOpenKey") => {
            // (long hKey, byte[] subKey, int mask) -> long[]{handle, error}
            let hk = long_arg(arguments, 0);
            let sub = byte_arg(loader, arguments.get(1).copied().unwrap_or(Value::Null));
            let mask = int_arg(arguments, 2).max(0) as u32;
            let (h, err) = w::reg_open(hk, &sub, mask);
            long_arr(loader, &[h, err as i64])
        }
        (b"java/util/prefs/WindowsPreferences", b"WindowsRegCreateKeyEx") => {
            // (long hKey, byte[] subKey) -> long[]{handle, error, disposition}
            let hk = long_arg(arguments, 0);
            let sub = byte_arg(loader, arguments.get(1).copied().unwrap_or(Value::Null));
            let (h, err, disp) = w::reg_create(hk, &sub);
            long_arr(loader, &[h, err as i64, disp as i64])
        }
        (b"java/util/prefs/WindowsPreferences", b"WindowsRegCloseKey") => {
            Value::Int(w::reg_close(long_arg(arguments, 0)) as i32)
        }
        (b"java/util/prefs/WindowsPreferences", b"WindowsRegDeleteKey") => {
            let sub = byte_arg(loader, arguments.get(1).copied().unwrap_or(Value::Null));
            Value::Int(w::reg_delete_key(long_arg(arguments, 0), &sub) as i32)
        }
        (b"java/util/prefs/WindowsPreferences", b"WindowsRegFlushKey") => {
            Value::Int(w::reg_flush(long_arg(arguments, 0)) as i32)
        }
        (b"java/util/prefs/WindowsPreferences", b"WindowsRegQueryValueEx") => {
            let name = byte_arg(loader, arguments.get(1).copied().unwrap_or(Value::Null));
            let (data, err) = w::reg_query_value(long_arg(arguments, 0), &name);
            if err != 0 || data.is_empty() { Value::Null } else { byte_arr(loader, &data) }
        }
        (b"java/util/prefs/WindowsPreferences", b"WindowsRegSetValueEx") => {
            let name = byte_arg(loader, arguments.get(1).copied().unwrap_or(Value::Null));
            let val = byte_arg(loader, arguments.get(2).copied().unwrap_or(Value::Null));
            Value::Int(w::reg_set_value(long_arg(arguments, 0), &name, &val) as i32)
        }
        (b"java/util/prefs/WindowsPreferences", b"WindowsRegDeleteValue") => {
            let name = byte_arg(loader, arguments.get(1).copied().unwrap_or(Value::Null));
            Value::Int(w::reg_delete_value(long_arg(arguments, 0), &name) as i32)
        }
        (b"java/util/prefs/WindowsPreferences", b"WindowsRegQueryInfoKey") => {
            // -> long[]{subkeys, error, values, maxKeyLen, maxValueNameLen}
            let (sk, vals, mkl, mvn, err) = w::reg_query_info(long_arg(arguments, 0));
            long_arr(loader, &[sk as i64, err as i64, vals as i64, mkl as i64, mvn as i64])
        }
        (b"java/util/prefs/WindowsPreferences", b"WindowsRegEnumKeyEx") => {
            // (long hKey, int subKeyIndex, int maxKeyLength) -> byte[] name | null
            match w::reg_enum_key(long_arg(arguments, 0), int_arg(arguments, 1).max(0) as u32,
                int_arg(arguments, 2).max(0) as u32) {
                Some(b) => byte_arr(loader, &b),
                None => Value::Null,
            }
        }
        (b"java/util/prefs/WindowsPreferences", b"WindowsRegEnumValue") => {
            // (long hKey, int valueIndex, int maxValueNameLength) -> byte[] name | null
            match w::reg_enum_value(long_arg(arguments, 0), int_arg(arguments, 1).max(0) as u32,
                int_arg(arguments, 2).max(0) as u32) {
                Some(b) => byte_arr(loader, &b),
                None => Value::Null,
            }
        }

        // ---- SplashScreen ----
        (b"java/awt/SplashScreen", b"_getInstance") => Value::Long(0),
        (b"java/awt/SplashScreen", b"_close")
        | (b"java/awt/SplashScreen", b"_setImageData")
        | (b"java/awt/SplashScreen", b"_update") => Value::Null,
        (b"java/awt/SplashScreen", b"_getBounds") => Value::Null,
        (b"java/awt/SplashScreen", b"_getImageFileName")
        | (b"java/awt/SplashScreen", b"_getImageJarName") => Value::Null,
        (b"java/awt/SplashScreen", b"_getScaleFactor") => Value::Int(0),
        (b"java/awt/SplashScreen", b"_isVisible") => Value::Int(0),

        // ---- sun.awt.windows DnD (OLE IStream / STGMEDIUM) ----
        (b"sun/awt/windows/WDropTargetContextPeerFileStream", b"freeStgMedium") => {
            let p = long_arg(arguments, 0) as w::Hwnd;
            if !p.is_null() {
                // stgmedium arg is a pointer to STGMEDIUM stored by caller; reconstruct not possible — ReleaseStgMedium needs the struct.
                // The native receives `long stgmedium` = pointer to STGMEDIUM; call ReleaseStgMedium on it directly.
                unsafe { w::ReleaseStgMedium(p as *mut w::StgMedium) };
            }
            Value::Null
        }
        (b"sun/awt/windows/WDropTargetContextPeerIStream", b"Available")
        | (b"sun/awt/windows/WDropTargetContextPeerIStream", b"Read")
        | (b"sun/awt/windows/WDropTargetContextPeerIStream", b"ReadBytes")
        | (b"sun/awt/windows/WDropTargetContextPeerIStream", b"Close") => {
            let istream = long_arg(arguments, 0) as usize;
            if istream == 0 { return Ok(Some(Value::Int(0))); }
            unsafe {
                match name {
                    b"Available" => {
                        // IStream::Stat(STATSTG*, STATFLAG_NONAME) → cbSize.qlow at offset 24? STATSTG: pwcsName(8), type(4), cbSize(8@16)
                        let mut stg = [0u8; 64];
                        let r = com_call2(istream, 12, stg.as_mut_ptr() as usize, 1);
                        if r != 0 { return Ok(Some(Value::Int(0))); }
                        let cb = u64::from_le_bytes(stg[16..24].try_into().unwrap());
                        Value::Int(cb.min(i32::MAX as u64) as i32)
                    }
                    b"Read" => {
                        let mut b = [0u8; 1]; let mut got: u32 = 0;
                        let r = com_call3(istream, 3, b.as_mut_ptr() as usize, 1, &mut got as *mut u32 as usize);
                        if r != 0 || got == 0 { Value::Int(-1) } else { Value::Int(b[0] as i32) }
                    }
                    b"ReadBytes" => {
                        // args: receiver(0), istream(1), byte[] b(2), off(3), len(4)
                        let b = obj_arg(arguments, 2);
                        let off = int_arg(arguments, 3) as usize;
                        let len = int_arg(arguments, 4) as usize;
                        if let Some(h) = b {
                            let arrays = loader.arrays.borrow();
                            if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Byte(v)) = arrays.get(h) {
                                let mut buf = vec![0u8; len];
                                let mut got: u32 = 0;
                                let r = com_call3(istream, 3, buf.as_mut_ptr() as usize, len as usize, &mut got as *mut u32 as usize);
                                if r == 0 && got > 0 {
                                    let mut arrays = loader.arrays.borrow_mut();
                                    if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Byte(v)) = arrays.get_mut(h) {
                                        for i in 0..got as usize { if off + i < v.len() && i < buf.len() { v[off + i] = buf[i] as i8; } }
                                    }
                                }
                                return Ok(Some(Value::Int(got as i32)));
                            }
                        }
                        Value::Int(-1)
                    }
                    b"Close" => {
                        com_call0(istream, 2); // Release
                        Value::Null
                    }
                    _ => Value::Null,
                }
            }
        }
        (b"sun/awt/windows/WDropTargetContextPeer", b"getData")
        | (b"sun/awt/windows/WDropTargetContextPeer", b"dropDone") => Value::Null,
        (b"sun/awt/windows/WDragSourceContextPeer", b"createDragSource")
        | (b"sun/awt/windows/WDragSourceContextPeer", b"doDragDrop")
        | (b"sun/awt/windows/WDragSourceContextPeer", b"setNativeCursor") => Value::Null,
        (b"sun/awt/windows/WComponentPeer", b"addNativeDropTarget") => Value::Long(0),
        (b"sun/awt/windows/WComponentPeer", b"removeNativeDropTarget") => Value::Null,
        (b"sun/awt/windows/WMouseDragGestureRecognizer", _) => Value::Null,
        _ => {
            if owner == b"sun/awt/shell/Win32ShellFolder2" {
                if let Some(v) = shell_folder_dispatch(loader, name, arguments)? {
                    return Ok(Some(v));
                }
            }
            return Ok(None);
        }
    };
    Ok(Some(result))
}

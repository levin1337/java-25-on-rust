//! Port of `awt_Palette.cpp` + `awt_Win32GraphicsDevice.cpp` (Initialize/GetColorModel)
//! + `dither.c` + `img_globals.c` (OpenJDK 25): per-screen color device state —
//! system/logical palettes, grayscale detection, ICM/DCD/CCM construction.

#![cfg(windows)]

use crate::share::classfile::classLoader::ClassLoader;
use crate::share::interpreter::bytecodeInterpreter::Value;
use crate::share::oops::instanceOop::InstanceOop;
use crate::share::runtime::javaCalls::{JavaCallArguments, JavaCalls};
use std::ffi::c_void;
use std::io;
use std::sync::Mutex;

// ---------------------------------------------------------------------------
// Win32 externs
// ---------------------------------------------------------------------------

type Hwnd = *mut c_void;

unsafe extern "system" {
    fn GetDC(hwnd: Hwnd) -> Hwnd;
    fn ReleaseDC(hwnd: Hwnd, dc: Hwnd) -> i32;
    fn CreateDCW(driver: *const u16, device: *const u16, port: *const u16, devmode: *const c_void) -> Hwnd;
    fn DeleteDC(dc: Hwnd) -> i32;
    fn GetDeviceCaps(dc: Hwnd, index: i32) -> i32;
    fn CreateCompatibleBitmap(dc: Hwnd, w: i32, h: i32) -> Hwnd;
    fn GetDIBits(dc: Hwnd, bmp: Hwnd, start: u32, lines: u32, bits: *mut c_void, info: *mut c_void, usage: u32) -> i32;
    fn DeleteObject(obj: Hwnd) -> i32;
    fn EnumDisplayMonitors(dc: Hwnd, rect: *const c_void, callback: Option<extern "system" fn(Hwnd, Hwnd, *const c_void, isize) -> i32>, lparam: isize) -> i32;
    fn GetMonitorInfoW(mon: Hwnd, info: *mut MonitorInfoEx) -> i32;
    fn GetSystemPaletteEntries(dc: Hwnd, start: u32, count: u32, entries: *mut PaletteEntry) -> i32;
    fn CreatePalette(log_palette: *const LogPalette) -> Hwnd;
    fn SelectPalette(dc: Hwnd, palette: Hwnd, force: i32) -> Hwnd;
    fn RealizePalette(dc: Hwnd) -> i32;
    fn GetNearestColor(dc: Hwnd, color: u32) -> u32;
}

#[repr(C)]
struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)]
struct MonitorInfoEx { size: u32, monitor: Rect, work: Rect, flags: u32, device: [u16; 32] }
#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
struct PaletteEntry { red: u8, green: u8, blue: u8, flags: u8 }
#[repr(C)]
struct LogPalette { version: u16, num: u16, entries: [PaletteEntry; 256] }
#[repr(C)]
struct BitmapInfoHeader {
    size: u32, width: i32, height: i32, planes: u16, bit_count: u16,
    compression: u32, size_image: u32, x_ppm: i32, y_ppm: i32,
    clr_used: u32, clr_important: u32,
}
#[repr(C)]
struct BitmapInfoColors { header: BitmapInfoHeader, colors: [u32; 256] }

const DIB_RGB_COLORS: u32 = 0;
const BI_RGB: u32 = 0;
const BI_BITFIELDS: u32 = 3;
const PC_EXPLICIT: u8 = 0;
const PC_NOCOLLAPSE: u8 = 0x20;
const MONITORINFOF_PRIMARY: u32 = 0x1;
const BITSPIXEL_CAP: i32 = 12;

const GS_NOTGRAY: i32 = 0;
const GS_INDEXGRAY: i32 = 1;
const GS_STATICGRAY: i32 = 2;
const GS_NONLINGRAY: i32 = 3;

const NON_GRAY: i32 = 0;
const LINEAR_STATIC_GRAY: i32 = 1;
const NON_LINEAR_STATIC_GRAY: i32 = 2;
const ERROR_GRAY: i32 = -1;

const CS_GRAY: i32 = 1003; // java.awt.color.ColorSpace.CS_GRAY
const OPAQUE: i32 = 1;     // java.awt.Transparency.OPAQUE
const TYPE_BYTE: i32 = 0;  // java.awt.image.DataBuffer.TYPE_BYTE

fn wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

// Nth monitor in EnumDisplayMonitors order (JDK Devices order).
fn monitor_for_screen(screen: i32) -> Option<Hwnd> {
    unsafe {
        struct Ctx { target: i32, index: i32, found: Hwnd }
        extern "system" fn cb(mon: Hwnd, _dc: Hwnd, _rect: *const c_void, lp: isize) -> i32 {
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

fn monitor_count() -> i32 {
    unsafe {
        let mut n = 0i32;
        extern "system" fn cb(_m: Hwnd, _d: Hwnd, _r: *const c_void, lp: isize) -> i32 {
            unsafe { *(lp as *mut i32) += 1; }
            1
        }
        EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(cb), &mut n as *mut i32 as isize);
        n.max(1)
    }
}

// Index of the primary monitor (AwtWin32GraphicsDevice::primaryIndex / GetDefaultDeviceIndex).
pub fn primary_screen() -> i32 {
    unsafe {
        struct Ctx { index: i32, found: i32 }
        extern "system" fn cb(mon: Hwnd, _dc: Hwnd, _rect: *const c_void, lp: isize) -> i32 {
            unsafe {
                let ctx = &mut *(lp as *mut Ctx);
                let mut mi: MonitorInfoEx = std::mem::zeroed();
                mi.size = std::mem::size_of::<MonitorInfoEx>() as u32;
                if GetMonitorInfoW(mon, &mut mi) != 0 && mi.flags & MONITORINFOF_PRIMARY != 0 {
                    ctx.found = ctx.index;
                }
                ctx.index += 1;
            }
            1
        }
        let mut ctx = Ctx { index: 0, found: -1 };
        EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(cb), &mut ctx as *mut Ctx as isize);
        if ctx.found >= 0 { ctx.found } else { 0 }
    }
}

// MakeDCFromMonitor: GetMonitorInfo(szDevice) -> CreateDCW, fallback GetDC(NULL).
fn dc_from_screen(screen: i32) -> Hwnd {
    unsafe {
        if let Some(mon) = monitor_for_screen(screen) {
            let mut mi: MonitorInfoEx = std::mem::zeroed();
            mi.size = std::mem::size_of::<MonitorInfoEx>() as u32;
            if GetMonitorInfoW(mon, &mut mi) != 0 {
                let dc = CreateDCW(wide("DISPLAY").as_ptr(), mi.device.as_ptr(),
                                   std::ptr::null(), std::ptr::null());
                if !dc.is_null() { return dc; }
            }
        }
        GetDC(std::ptr::null_mut())
    }
}

// ---------------------------------------------------------------------------
// dither.c — ordered dither arrays, inverse gray LUT, color cube inverse LUT
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct ColorData {
    oda_red: [i8; 64],
    oda_green: [i8; 64],
    oda_blue: [i8; 64],
    gray_inverse: Option<Vec<i32>>,
    represents_primaries: i32,
}

static DITHER_COMPUTED: Mutex<bool> = Mutex::new(false);
static STD_ODA_RED: Mutex<Option<Box<[i8; 64]>>> = Mutex::new(None);
static STD_ODA_GREEN: Mutex<Option<Box<[i8; 64]>>> = Mutex::new(None);
static STD_ODA_BLUE: Mutex<Option<Box<[i8; 64]>>> = Mutex::new(None);

// img_globals.c:80 make_sgn_ordered_dither_array — flat index (i<<3)+j
fn make_sgn_ordered_dither_array(oda: &mut [i8; 64], minerr: i32, maxerr: i32) {
    oda[0] = 0;
    let mut k = 1;
    while k < 8 {
        for i in 0..k {
            for j in 0..k {
                let base = (i << 3) + j;
                oda[base] = oda[base] * 4;
                oda[((i + k) << 3) + j + k] = oda[base] + 1;
                oda[(i << 3) + j + k] = oda[base] + 2;
                oda[((i + k) << 3) + j] = oda[base] + 3;
            }
        }
        k *= 2;
    }
    let mut idx = 0;
    for _ in 0..64 {
        oda[idx] = (oda[idx] as i32 * (maxerr - minerr) / 64 + minerr) as i8;
        idx += 1;
    }
}

// dither.c:255 initDitherTables — computes std arrays once, copies to cData.
fn init_dither_tables(cdata: &mut ColorData) {
    let mut computed = DITHER_COMPUTED.lock().unwrap();
    if !*computed {
        let cmapsize = 256.0f64;
        let i = (256.0 / cmapsize.powf(1.0 / 3.0)) as i32;
        let mut red = [0i8; 64];
        let mut green = [0i8; 64];
        let mut blue = [0i8; 64];
        make_sgn_ordered_dither_array(&mut red, -i / 2, i / 2);
        make_sgn_ordered_dither_array(&mut green, -i / 2, i / 2);
        make_sgn_ordered_dither_array(&mut blue, -i / 2, i / 2);
        // flip green horizontally, blue vertically (dither.c)
        for i in 0..8 {
            for j in 0..4 {
                let k = green[(i << 3) + j];
                green[(i << 3) + j] = green[(i << 3) + 7 - j];
                green[(i << 3) + 7 - j] = k;
                let k = blue[(j << 3) + i];
                blue[(j << 3) + i] = blue[((7 - j) << 3) + i];
                blue[((7 - j) << 3) + i] = k;
            }
        }
        *STD_ODA_RED.lock().unwrap() = Some(Box::new(red));
        *STD_ODA_GREEN.lock().unwrap() = Some(Box::new(green));
        *STD_ODA_BLUE.lock().unwrap() = Some(Box::new(blue));
        *computed = true;
    }
    cdata.oda_red = **STD_ODA_RED.lock().unwrap().as_ref().unwrap();
    cdata.oda_green = **STD_ODA_GREEN.lock().unwrap().as_ref().unwrap();
    cdata.oda_blue = **STD_ODA_BLUE.lock().unwrap().as_ref().unwrap();
}

// dither.c:35 initInverseGrayLut
fn init_inverse_gray_lut(prgb: &[u32], cdata: &mut ColorData) {
    let mut inverse = vec![-1i32; 256];
    for (i, &rgb) in prgb.iter().enumerate() {
        if rgb == 0 { continue; } // transparent black
        let r = ((rgb >> 16) & 0xff) as i32;
        let g = ((rgb >> 8) & 0xff) as i32;
        let b = (rgb & 0xff) as i32;
        if b == r && b == g { inverse[b as usize] = i as i32; }
    }
    let mut lastindex = -1i32;
    let mut lastgray = -1i32;
    let mut missing = false;
    for i in 0..256 {
        if inverse[i] < 0 {
            inverse[i] = lastgray;
            missing = true;
        } else {
            lastgray = inverse[i];
            if missing {
                lastindex = if lastindex < 0 { 0 } else { (i as i32 + lastindex) / 2 };
                while lastindex < i as i32 {
                    inverse[lastindex as usize] = lastgray;
                    lastindex += 1;
                }
            }
            lastindex = i as i32;
            missing = false;
        }
    }
    cdata.gray_inverse = Some(inverse);
}

// dither.c initCubemap — JDK recurseLevel builds one cube level per call:
// all depth-d entries produce depth-(d+1) children, iterating prior entries
// in REVERSE insertion order; INSERTNEW dedups via usedFlags so the first
// discoverer claims the vertex. Level-order BFS with reversed parent order
// is exactly equivalent.
fn init_cubemap(cmap: &[u32]) -> Option<Box<[u8; 32768]>> {
    const CUBE: usize = 32768; // 32^3
    let mut used = vec![0u8; CUBE];
    let mut ilut = vec![0u8; CUBE];
    let cmap_len = cmap.len();
    let cmap_mid = (cmap_len >> 1) + (cmap_len & 1);
    let mut frontier_rgb: Vec<u16> = Vec::new();
    let mut frontier_idx: Vec<u8> = Vec::new();
    let insert = |rgb: u16, index: usize,
                      used: &mut Vec<u8>, ilut: &mut Vec<u8>,
                      fr: &mut Vec<u16>, fi: &mut Vec<u8>| {
        let r = rgb as usize;
        if used[r] == 0 {
            used[r] = 1;
            ilut[r] = index as u8;
            fr.push(rgb);
            fi.push(index as u8);
        }
    };
    for i in 0..cmap_mid {
        for k in 0..2 {
            let pixel = if k == 0 { cmap[i] } else { cmap[cmap_len - i - 1] };
            let index = if k == 0 { i } else { cmap_len - i - 1 };
            let rgb: u16 = (((pixel & 0x00f80000) >> 9) | ((pixel & 0x0000f800) >> 6) | ((pixel & 0xf8) >> 3)) as u16;
            insert(rgb, index, &mut used, &mut ilut, &mut frontier_rgb, &mut frontier_idx);
        }
    }
    const MASKS: [(u16, u16); 3] = [(0x7c00, 0x0400), (0x03e0, 0x0020), (0x001f, 0x0001)];
    loop {
        let mut next_rgb: Vec<u16> = Vec::new();
        let mut next_idx: Vec<u8> = Vec::new();
        // JDK iterates prior entries in reverse insertion order.
        for n in (0..frontier_rgb.len()).rev() {
            let rgb = frontier_rgb[n];
            let index = frontier_idx[n];
            for &(mask, delta) in &MASKS {
                if (rgb & mask).wrapping_add(delta) <= mask {
                    let v = rgb.wrapping_add(delta);
                    insert(v, index as usize, &mut used, &mut ilut, &mut next_rgb, &mut next_idx);
                }
                if (rgb & mask) >= delta {
                    let v = rgb.wrapping_sub(delta);
                    insert(v, index as usize, &mut used, &mut ilut, &mut next_rgb, &mut next_idx);
                }
            }
        }
        if next_rgb.is_empty() { break; }
        frontier_rgb = next_rgb;
        frontier_idx = next_idx;
    }
    let mut out = Box::new([0u8; 32768]);
    out.copy_from_slice(&ilut[..CUBE]);
    Some(out)
}

// ---------------------------------------------------------------------------
// awt_Palette.cpp — system palette fetch/classify, logical palette
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct GdevPalette {
    system_win32: Vec<PaletteEntry>, // 256 PALETTEENTRY
    num_system_entries: usize,
    system_argb: [u32; 256],
    logical_entries: [u32; 256],
    logical_palette: Hwnd,
    system_inverse_lut: Option<Box<[u8; 32768]>>,
}

// HPALETTE handle — only dereferenced on the toolkit thread.
unsafe impl Send for GdevPalette {}
unsafe impl Send for GdevState {}

struct GdevState {
    initialized: bool,
    grayscale: i32,
    bits_per_pixel: i32,
    masks: [u32; 3],
    palette: Option<Box<GdevPalette>>,
    cdata: Option<Box<ColorData>>,
    // gpBitmapInfo — header + 256 color slots (masks for >8bpp, palette for 8bpp)
    bitmap_info: Option<Box<BitmapInfoColors>>,
}

static GDEV_STATES: Mutex<Vec<GdevState>> = Mutex::new(Vec::new());

fn ensure_states() {
    let mut v = GDEV_STATES.lock().unwrap();
    let n = monitor_count() as usize;
    while v.len() < n {
        v.push(GdevState {
            initialized: false, grayscale: GS_NOTGRAY, bits_per_pixel: 0,
            masks: [0; 3], palette: None, cdata: None, bitmap_info: None,
        });
    }
}

// AwtPalette::FetchPaletteEntries — GetSystemPaletteEntries + driver workaround.
fn fetch_palette_entries(dc: Hwnd) -> Vec<PaletteEntry> {
    unsafe {
        let mut pe = [PaletteEntry { red: 0, green: 0, blue: 0, flags: 0 }; 256];
        let n = GetSystemPaletteEntries(dc, 0, 256, pe.as_mut_ptr());
        if n > 0 { return pe[..(n.min(256)) as usize].to_vec(); }
        // Workaround: explicit 256-entry palette, realize, GetNearestColor.
        let mut logpal: LogPalette = std::mem::zeroed();
        logpal.version = 0x300;
        logpal.num = 256;
        for (i, e) in logpal.entries.iter_mut().enumerate() {
            *e = PaletteEntry { red: i as u8, green: 0, blue: 0, flags: PC_EXPLICIT };
        }
        let hpal = CreatePalette(&logpal);
        if hpal.is_null() { return Vec::new(); }
        let old = SelectPalette(dc, hpal, 1);
        if old.is_null() { DeleteObject(hpal); return Vec::new(); }
        RealizePalette(dc);
        let mut out = Vec::with_capacity(256);
        for i in 0..256u32 {
            let rgb = GetNearestColor(dc, i); // PALETTEINDEX(i)
            out.push(PaletteEntry {
                red: ((rgb >> 16) & 0xff) as u8,
                green: ((rgb >> 8) & 0xff) as u8,
                blue: (rgb & 0xff) as u8,
                flags: 0,
            });
        }
        SelectPalette(dc, old, 0);
        DeleteObject(hpal);
        RealizePalette(dc);
        out
    }
}

// AwtPalette::GetGSType
fn get_gs_type(pe: &[PaletteEntry]) -> i32 {
    let mut is_gray = true;
    let mut is_linear = true;
    let mut is_non_linear = true;
    let mut used = [false; 256];
    for (i, e) in pe.iter().enumerate().take(256) {
        let (r, g, b) = (e.red, e.green, e.blue);
        if !(r == g && r == b) { is_gray = false; break; }
        if r as usize != i { is_linear = false; }
        used[r as usize] = true;
    }
    if is_gray && !is_linear {
        for i in 0..256 { if !used[i] { is_non_linear = false; break; } }
    }
    if !is_gray { return NON_GRAY; }
    if is_linear { return LINEAR_STATIC_GRAY; }
    if is_non_linear { return NON_LINEAR_STATIC_GRAY; }
    ERROR_GRAY
}

// customPalette — awt_CustomPaletteDef.h (236 entries, flags=PC_NOCOLLAPSE)
static CUSTOM_PALETTE: [(u8, u8, u8, u8); 236] = [
    (0x04,0x04,0x04,0x20), (0x08,0x08,0x08,0x20), (0x0c,0x0c,0x0c,0x20), (0x11,0x11,0x11,0x20), (0x16,0x16,0x16,0x20), (0x1c,0x1c,0x1c,0x20), (0x22,0x22,0x22,0x20), (0x29,0x29,0x29,0x20),
    (0x55,0x55,0x55,0x20), (0x4d,0x4d,0x4d,0x20), (0x42,0x42,0x42,0x20), (0x39,0x39,0x39,0x20), (0xff,0x7c,0x80,0x20), (0xff,0x50,0x50,0x20), (0xd6,0x00,0x93,0x20), (0xcc,0xec,0xff,0x20),
    (0xef,0xd6,0xc6,0x20), (0xe7,0xe7,0xd6,0x20), (0xad,0xa9,0x90,0x20), (0x33,0x00,0x00,0x20), (0x66,0x00,0x00,0x20), (0x99,0x00,0x00,0x20), (0xcc,0x00,0x00,0x20), (0x00,0x33,0x00,0x20),
    (0x33,0x33,0x00,0x20), (0x66,0x33,0x00,0x20), (0x99,0x33,0x00,0x20), (0xcc,0x33,0x00,0x20), (0xff,0x33,0x00,0x20), (0x00,0x66,0x00,0x20), (0x33,0x66,0x00,0x20), (0x66,0x66,0x00,0x20),
    (0x99,0x66,0x00,0x20), (0xcc,0x66,0x00,0x20), (0xff,0x66,0x00,0x20), (0x00,0x99,0x00,0x20), (0x33,0x99,0x00,0x20), (0x66,0x99,0x00,0x20), (0x99,0x99,0x00,0x20), (0xcc,0x99,0x00,0x20),
    (0xff,0x99,0x00,0x20), (0x00,0xcc,0x00,0x20), (0x33,0xcc,0x00,0x20), (0x66,0xcc,0x00,0x20), (0x99,0xcc,0x00,0x20), (0xcc,0xcc,0x00,0x20), (0xff,0xcc,0x00,0x20), (0x66,0xff,0x00,0x20),
    (0x99,0xff,0x00,0x20), (0xcc,0xff,0x00,0x20), (0x00,0x00,0x33,0x20), (0x33,0x00,0x33,0x20), (0x66,0x00,0x33,0x20), (0x99,0x00,0x33,0x20), (0xcc,0x00,0x33,0x20), (0xff,0x00,0x33,0x20),
    (0x00,0x33,0x33,0x20), (0x33,0x33,0x33,0x20), (0x66,0x33,0x33,0x20), (0x99,0x33,0x33,0x20), (0xcc,0x33,0x33,0x20), (0xff,0x33,0x33,0x20), (0x00,0x66,0x33,0x20), (0x33,0x66,0x33,0x20),
    (0x66,0x66,0x33,0x20), (0x99,0x66,0x33,0x20), (0xcc,0x66,0x33,0x20), (0xff,0x66,0x33,0x20), (0x00,0x99,0x33,0x20), (0x33,0x99,0x33,0x20), (0x66,0x99,0x33,0x20), (0x99,0x99,0x33,0x20),
    (0xcc,0x99,0x33,0x20), (0xff,0x99,0x33,0x20), (0x00,0xcc,0x33,0x20), (0x33,0xcc,0x33,0x20), (0x66,0xcc,0x33,0x20), (0x99,0xcc,0x33,0x20), (0xcc,0xcc,0x33,0x20), (0xff,0xcc,0x33,0x20),
    (0x33,0xff,0x33,0x20), (0x66,0xff,0x33,0x20), (0x99,0xff,0x33,0x20), (0xcc,0xff,0x33,0x20), (0xff,0xff,0x33,0x20), (0x00,0x00,0x66,0x20), (0x33,0x00,0x66,0x20), (0x66,0x00,0x66,0x20),
    (0x99,0x00,0x66,0x20), (0xcc,0x00,0x66,0x20), (0xff,0x00,0x66,0x20), (0x00,0x33,0x66,0x20), (0x33,0x33,0x66,0x20), (0x66,0x33,0x66,0x20), (0x99,0x33,0x66,0x20), (0xcc,0x33,0x66,0x20),
    (0xff,0x33,0x66,0x20), (0x00,0x66,0x66,0x20), (0x33,0x66,0x66,0x20), (0x66,0x66,0x66,0x20), (0x99,0x66,0x66,0x20), (0xcc,0x66,0x66,0x20), (0x00,0x99,0x66,0x20), (0x33,0x99,0x66,0x20),
    (0x66,0x99,0x66,0x20), (0x99,0x99,0x66,0x20), (0xcc,0x99,0x66,0x20), (0xff,0x99,0x66,0x20), (0x00,0xcc,0x66,0x20), (0x33,0xcc,0x66,0x20), (0x99,0xcc,0x66,0x20), (0xcc,0xcc,0x66,0x20),
    (0xff,0xcc,0x66,0x20), (0x00,0xff,0x66,0x20), (0x33,0xff,0x66,0x20), (0x99,0xff,0x66,0x20), (0xcc,0xff,0x66,0x20), (0xff,0x00,0xcc,0x20), (0xcc,0x00,0xff,0x20), (0x00,0x99,0x99,0x20),
    (0x99,0x33,0x99,0x20), (0x99,0x00,0x99,0x20), (0xcc,0x00,0x99,0x20), (0x00,0x00,0x99,0x20), (0x33,0x33,0x99,0x20), (0x66,0x00,0x99,0x20), (0xcc,0x33,0x99,0x20), (0xff,0x00,0x99,0x20),
    (0x00,0x66,0x99,0x20), (0x33,0x66,0x99,0x20), (0x66,0x33,0x99,0x20), (0x99,0x66,0x99,0x20), (0xcc,0x66,0x99,0x20), (0xff,0x33,0x99,0x20), (0x33,0x99,0x99,0x20), (0x66,0x99,0x99,0x20),
    (0x99,0x99,0x99,0x20), (0xcc,0x99,0x99,0x20), (0xff,0x99,0x99,0x20), (0x00,0xcc,0x99,0x20), (0x33,0xcc,0x99,0x20), (0x66,0xcc,0x66,0x20), (0x99,0xcc,0x99,0x20), (0xcc,0xcc,0x99,0x20),
    (0xff,0xcc,0x99,0x20), (0x00,0xff,0x99,0x20), (0x33,0xff,0x99,0x20), (0x66,0xcc,0x99,0x20), (0x99,0xff,0x99,0x20), (0xcc,0xff,0x99,0x20), (0xff,0xff,0x99,0x20), (0x00,0x00,0xcc,0x20),
    (0x33,0x00,0x99,0x20), (0x66,0x00,0xcc,0x20), (0x99,0x00,0xcc,0x20), (0xcc,0x00,0xcc,0x20), (0x00,0x33,0x99,0x20), (0x33,0x33,0xcc,0x20), (0x66,0x33,0xcc,0x20), (0x99,0x33,0xcc,0x20),
    (0xcc,0x33,0xcc,0x20), (0xff,0x33,0xcc,0x20), (0x00,0x66,0xcc,0x20), (0x33,0x66,0xcc,0x20), (0x66,0x66,0x99,0x20), (0x99,0x66,0xcc,0x20), (0xcc,0x66,0xcc,0x20), (0xff,0x66,0x99,0x20),
    (0x00,0x99,0xcc,0x20), (0x33,0x99,0xcc,0x20), (0x66,0x99,0xcc,0x20), (0x99,0x99,0xcc,0x20), (0xcc,0x99,0xcc,0x20), (0xff,0x99,0xcc,0x20), (0x00,0xcc,0xcc,0x20), (0x33,0xcc,0xcc,0x20),
    (0x66,0xcc,0xcc,0x20), (0x99,0xcc,0xcc,0x20), (0xcc,0xcc,0xcc,0x20), (0xff,0xcc,0xcc,0x20), (0x00,0xff,0xcc,0x20), (0x33,0xff,0xcc,0x20), (0x66,0xff,0x99,0x20), (0x99,0xff,0xcc,0x20),
    (0xcc,0xff,0xcc,0x20), (0xff,0xff,0xcc,0x20), (0x33,0x00,0xcc,0x20), (0x66,0x00,0xff,0x20), (0x99,0x00,0xff,0x20), (0x00,0x33,0xcc,0x20), (0x33,0x33,0xff,0x20), (0x66,0x33,0xff,0x20),
    (0x99,0x33,0xff,0x20), (0xcc,0x33,0xff,0x20), (0xff,0x33,0xff,0x20), (0x00,0x66,0xff,0x20), (0x33,0x66,0xff,0x20), (0x66,0x66,0xcc,0x20), (0x99,0x66,0xff,0x20), (0xcc,0x66,0xff,0x20),
    (0xff,0x66,0xcc,0x20), (0x00,0x99,0xff,0x20), (0x33,0x99,0xff,0x20), (0x66,0x99,0xff,0x20), (0x99,0x99,0xff,0x20), (0xcc,0x99,0xff,0x20), (0xff,0x99,0xff,0x20), (0x00,0xcc,0xff,0x20),
    (0x33,0xcc,0xff,0x20), (0x66,0xcc,0xff,0x20), (0x99,0xcc,0xff,0x20), (0xcc,0xcc,0xff,0x20), (0xff,0xcc,0xff,0x20), (0x33,0xff,0xff,0x20), (0x66,0xff,0xcc,0x20), (0x99,0xff,0xff,0x20),
    (0xcc,0xff,0xff,0x20), (0xff,0x66,0x66,0x20), (0x66,0xff,0x66,0x20), (0xff,0xff,0x66,0x20), (0x66,0x66,0xff,0x20), (0xff,0x66,0xff,0x20), (0x66,0xff,0xff,0x20), (0xa5,0x00,0x21,0x20),
    (0x5f,0x5f,0x5f,0x20), (0x77,0x77,0x77,0x20), (0x86,0x86,0x86,0x20), (0x96,0x96,0x96,0x20), (0xcb,0xcb,0xcb,0x20), (0xb2,0xb2,0xb2,0x20), (0xd7,0xd7,0xd7,0x20), (0xdd,0xdd,0xdd,0x20),
    (0xe3,0xe3,0xe3,0x20), (0xea,0xea,0xea,0x20), (0xf1,0xf1,0xf1,0x20), (0xf8,0xf8,0xf8,0x20),
];

// AwtPalette::Update — refresh system palette entries + grayscale detection.
fn palette_update(state: &mut GdevState, screen: i32) -> bool {
    let dc = dc_from_screen(screen);
    if dc.is_null() { return false; }
    let bpp = unsafe { GetDeviceCaps(dc, BITSPIXEL_CAP) };
    unsafe { ReleaseDC(std::ptr::null_mut(), dc); }
    if bpp != 8 { return false; }

    let dc = dc_from_screen(screen);
    let pe = fetch_palette_entries(dc);
    unsafe { ReleaseDC(std::ptr::null_mut(), dc); }
    if pe.is_empty() { return false; }

    let pal = state.palette.get_or_insert_with(|| {
        Box::new(GdevPalette {
            system_win32: vec![PaletteEntry { red: 0, green: 0, blue: 0, flags: 0 }; 256],
            num_system_entries: 0,
            system_argb: [0; 256],
            logical_entries: [0; 256],
            logical_palette: std::ptr::null_mut(),
            system_inverse_lut: None,
        })
    });

    // unchanged?
    if pal.num_system_entries == pe.len()
        && pal.system_win32[..pe.len()] == pe[..] {
        return false;
    }
    let n = pe.len().min(256);
    pal.system_win32[..n].copy_from_slice(&pe[..n]);
    pal.num_system_entries = n;

    let gs_type = get_gs_type(&pal.system_win32[..n]);
    let force_gray = std::env::var_os("FORCEGRAY").is_some();
    let (mut start, mut end) = (0usize, n.saturating_sub(1));
    if gs_type == LINEAR_STATIC_GRAY {
        state.grayscale = GS_STATICGRAY;
    } else if gs_type == NON_LINEAR_STATIC_GRAY {
        state.grayscale = GS_NONLINGRAY;
    } else if force_gray {
        // zero first/last ten entries (JDK bug-compatible ordering)
        for i in 0..10 {
            pal.system_argb[i] = 0;
            pal.system_argb[i + 246] = 0;
        }
        end = n.saturating_sub(20);
        start = 10;
        state.grayscale = GS_INDEXGRAY;
    } else {
        state.grayscale = GS_NOTGRAY;
    }

    for i in start..=end.min(255) {
        let e = pal.system_win32[i];
        pal.system_argb[i] = 0xff00_0000 | ((e.red as u32) << 16) | ((e.green as u32) << 8) | e.blue as u32;
    }

    pal.system_inverse_lut = init_cubemap(&pal.system_argb[..n]);

    if state.grayscale == GS_NONLINGRAY || state.grayscale == GS_INDEXGRAY {
        if let Some(cd) = state.cdata.as_mut() {
            init_inverse_gray_lut(&pal.system_argb, cd);
        }
    }
    true
}

// AwtPalette::UpdateLogical — build custom palette + CreatePalette.
fn palette_update_logical(state: &mut GdevState) {
    let Some(pal) = state.palette.as_mut() else { return };
    let mut entries = pal.system_win32.clone();
    entries.resize(256, PaletteEntry { red: 0, green: 0, blue: 0, flags: 0 });

    if state.grayscale == GS_INDEXGRAY {
        let m = 255.0f32 / 235.0;
        let mut g = 0.5f32;
        for i in 10..246 {
            let v = g as u8;
            entries[i] = PaletteEntry { red: v, green: v, blue: v, flags: PC_NOCOLLAPSE };
            g += m;
        }
    } else if state.grayscale == GS_NOTGRAY {
        for i in 10..246 {
            let (r, gg, b, f) = CUSTOM_PALETTE[i - 10];
            entries[i] = PaletteEntry { red: r, green: gg, blue: b, flags: f };
        }
    }

    unsafe {
        let mut logpal: LogPalette = std::mem::zeroed();
        logpal.version = 0x300;
        logpal.num = 256;
        logpal.entries[..256].copy_from_slice(&entries[..256]);
        pal.logical_palette = CreatePalette(&logpal);
    }
    for i in 0..256 {
        let e = entries[i];
        pal.logical_entries[i] = 0xff00_0000 | ((e.red as u32) << 16) | ((e.green as u32) << 8) | e.blue as u32;
    }
}

// ---------------------------------------------------------------------------
// AwtWin32GraphicsDevice::Initialize — GetDIBits probe + palette init
// ---------------------------------------------------------------------------

fn gdev_initialize(state: &mut GdevState, screen: i32) {
    if state.initialized { return; }
    state.initialized = true;

    let dc = dc_from_screen(screen);
    if dc.is_null() { return; }
    state.bits_per_pixel = unsafe { GetDeviceCaps(dc, BITSPIXEL_CAP) };
    unsafe { ReleaseDC(std::ptr::null_mut(), dc); }

    let mut bi = BitmapInfoColors {
        header: BitmapInfoHeader {
            size: 40, width: 0, height: 0, planes: 1, bit_count: 0,
            compression: BI_RGB, size_image: 0, x_ppm: 0, y_ppm: 0,
            clr_used: 0, clr_important: 0,
        },
        colors: [0; 256],
    };

    let hbm_dc = dc_from_screen(screen);
    if hbm_dc.is_null() { return; }
    let hbm = unsafe { CreateCompatibleBitmap(hbm_dc, 1, 1) };
    if hbm.is_null() { unsafe { DeleteDC(hbm_dc); } return; }
    unsafe {
        GetDIBits(hbm_dc, hbm, 0, 1, std::ptr::null_mut(), &mut bi as *mut _ as *mut c_void, DIB_RGB_COLORS);
    }

    if state.bits_per_pixel > 8 {
        if state.bits_per_pixel != 24 {
            bi.header.compression = BI_BITFIELDS;
            let mut foo: i32 = 0;
            let r = unsafe {
                GetDIBits(hbm_dc, hbm, 0, 1, &mut foo as *mut _ as *mut c_void,
                          &mut bi as *mut _ as *mut c_void, DIB_RGB_COLORS)
            };
            if r == 0 {
                // Bug 4684966 fallback masks
                state.masks = match state.bits_per_pixel {
                    15 => [0x7c00, 0x03e0, 0x001f],
                    16 => [0xf800, 0x07e0, 0x001f],
                    _   => [0xff0000, 0x00ff00, 0x0000ff],
                };
            } else {
                state.masks = [bi.colors[0], bi.colors[1], bi.colors[2]];
            }
            // compute r/g/b offsets+scales (ImgColorData) — port of the loops
            let (mut ro, mut rs, mut go, mut gs, mut bo, mut bs) = (0i32, 0i32, 0i32, 0i32, 0i32, 0i32);
            let mut ri = state.masks[0];
            while ri & 1 == 0 { ro += 1; ri >>= 1; }
            while ri < 0x80 { rs += 1; ri <<= 1; }
            let mut gi = state.masks[1];
            while gi & 1 == 0 { go += 1; gi >>= 1; }
            while gi < 0x80 { gs += 1; gi <<= 1; }
            let mut bi2 = state.masks[2];
            while bi2 & 1 == 0 { bo += 1; bi2 >>= 1; }
            while bi2 < 0x80 { bs += 1; bi2 <<= 1; }
            if bo == 0 && go == 5 && ro == 10 && bs == 3 && gs == 3 && rs == 3 {
                state.bits_per_pixel = 15;
                bi.header.compression = BI_RGB;
            }
        } else {
            // 24 bpp
            bi.header.bit_count = 24;
            bi.header.compression = BI_RGB;
            bi.colors[0] = 0x0000ff;
            bi.colors[1] = 0x00ff00;
            bi.colors[2] = 0xff0000;
        }
    } else {
        // <=8 bpp: palette device
        bi.header.bit_count = 8;
        bi.header.compression = BI_RGB;
        bi.header.clr_used = 256;
        bi.header.clr_important = 256;
        if state.cdata.is_none() {
            let mut cd = ColorData {
                oda_red: [0; 64], oda_green: [0; 64], oda_blue: [0; 64],
                gray_inverse: None, represents_primaries: 0,
            };
            init_dither_tables(&mut cd);
            state.cdata = Some(Box::new(cd));
        }
        palette_update(state, screen);
        palette_update_logical(state);
    }
    unsafe {
        DeleteObject(hbm);
        DeleteDC(hbm_dc);
    }
    state.bitmap_info = Some(Box::new(bi));
}

// ---------------------------------------------------------------------------
// GetColorModel + JNI dispatch
// ---------------------------------------------------------------------------

fn new_object<'a>(
    loader: &ClassLoader<'a>, name: &[u8], ctor_desc: &[u8],
    push_args: impl FnOnce(&mut JavaCallArguments<'a>),
    output: &mut dyn io::Write,
) -> io::Result<Option<usize>> {
    let klass = loader.load(name)?;
    let obj = InstanceOop::new(klass.clone())?;
    let hd = loader.alloc_object(obj);
    let mut call = JavaCallArguments::with_receiver(Value::Object(hd));
    push_args(&mut call);
    JavaCalls::call_special(loader, &klass, b"<init>", ctor_desc, &call, output)?;
    Ok(Some(hd))
}

// AwtWin32GraphicsDevice::GetColorModel(env, dynamic)
pub fn make_color_model<'a>(
    loader: &ClassLoader<'a>, output: &mut dyn io::Write, screen: i32, dynamic: bool,
) -> io::Result<Option<usize>> {
    ensure_states();
    let mut states = GDEV_STATES.lock().unwrap();
    let idx = screen.max(0) as usize;
    if idx >= states.len() { return Ok(None); }
    gdev_initialize(&mut states[idx], screen);
    let state = &states[idx];
    let bpp = state.bits_per_pixel;

    if bpp == 24 {
        return new_object(loader, b"sun/awt/Win32ColorModel24", b"()V",
                          |_| {}, output);
    }
    if bpp > 8 {
        let masks = state.masks;
        let numbits = (masks[0] | masks[1] | masks[2]).count_ones() as i32;
        return new_object(loader, b"java/awt/image/DirectColorModel", b"(IIII)V",
                          |c| { c.push_int(numbits); c.push_int(masks[0] as i32); c.push_int(masks[1] as i32); c.push_int(masks[2] as i32); },
                          output);
    }
    if state.grayscale == GS_STATICGRAY {
        // ColorSpace.getInstance(CS_GRAY) → ComponentColorModel
        let cs_klass = loader.load(b"java/awt/color/ColorSpace")?;
        let mut call = JavaCallArguments::new();
        call.push_int(CS_GRAY);
        let res = JavaCalls::call_static(loader, &cs_klass, b"getInstance",
            b"(I)Ljava/awt/color/ColorSpace;", &call, output)?;
        let Some(Value::Object(cspace)) = res else { return Ok(None) };
        let bits = int_arr_local(loader, &[8]);
        return new_object(loader, b"java/awt/image/ComponentColorModel",
            b"(Ljava/awt/color/ColorSpace;[IZZII)V",
            |c| {
                c.push_oop(Value::Object(cspace));
                c.push_oop(bits);
                c.push_int(0); c.push_int(0);
                c.push_int(OPAQUE); c.push_int(TYPE_BYTE);
            }, output);
    }
    // 8bpp indexed
    let Some(pal) = state.palette.as_ref() else { return Ok(None) };
    let mut hrgb = vec![0i32; 256];
    let mut valid_bits: Option<Value> = None;
    let mut allvalid = true;
    if state.grayscale == GS_INDEXGRAY {
        // first/last 10 entries transparent black; middle = logicalEntries[10..246]
        for i in 10..246 {
            hrgb[i] = pal.logical_entries[i] as i32;
        }
        let mut vbits = [0xffu8; 32];
        vbits[0] = 0;
        vbits[1] = 0xffu8 >> 2;
        vbits[30] = 0xffu8 << 2;
        vbits[31] = 0;
        let barr = byte_arr_local(loader, &vbits);
        let bi_klass = loader.load(b"java/math/BigInteger")?;
        let obj = InstanceOop::new(bi_klass.clone())?;
        let hd = loader.alloc_object(obj);
        let mut call = JavaCallArguments::with_receiver(Value::Object(hd));
        call.push_oop(Value::PrimitiveArray(barr));
        JavaCalls::call_special(loader, &bi_klass, b"<init>", b"([B)V", &call, output)?;
        valid_bits = Some(Value::Object(hd));
        allvalid = false;
    } else {
        let src = if dynamic { &pal.system_argb } else { &pal.logical_entries };
        for i in 0..256 { hrgb[i] = src[i] as i32; }
    }
    let _ = allvalid;
    let hrgb_v = int_arr_local(loader, &hrgb);
    new_object(loader, b"java/awt/image/IndexColorModel", b"(II[IIILjava/math/BigInteger;)V",
        |c| {
            c.push_int(8); c.push_int(256);
            c.push_oop(hrgb_v);
            c.push_int(0); c.push_int(TYPE_BYTE);
            match valid_bits { Some(v) => c.push_oop(v), None => c.push_oop(Value::Null) }
        }, output)
}

fn int_arr_local<'a>(loader: &ClassLoader<'a>, vals: &[i32]) -> Value<'a> {
    let h = loader.alloc_type_array(crate::share::oops::typeArrayOop::TypeArrayOop::Int(vals.to_vec()));
    Value::PrimitiveArray(h)
}
fn byte_arr_local<'a>(loader: &ClassLoader<'a>, vals: &[u8]) -> usize {
    let v: Vec<i8> = vals.iter().map(|&b| b as i8).collect();
    loader.alloc_type_array(crate::share::oops::typeArrayOop::TypeArrayOop::Byte(v))
}

/// Dispatch entry: (owner, name) → Option<Value>
pub fn dispatch<'a>(
    loader: &ClassLoader<'a>,
    owner: &[u8], name: &[u8],
    arguments: &[Value<'a>],
    output: &mut dyn io::Write,
) -> io::Result<Option<Value<'a>>> {
    match (owner, name) {
        (b"sun/awt/Win32GraphicsDevice", b"makeColorModel") => {
            // args: this(0), screen(1), dynamic(2)
            let screen = match arguments.get(1) { Some(Value::Int(v)) => *v, _ => 0 };
            let dynamic = matches!(arguments.get(2), Some(Value::Int(1)) | Some(Value::Int(-1)));
            Ok(make_color_model(loader, output, screen, dynamic)?.map(Value::Object))
        }
        (b"sun/awt/windows/WToolkit", b"makeColorModel") => {
            // static: GetColorModel(env, FALSE, GetDefaultDeviceIndex())
            Ok(make_color_model(loader, output, primary_screen(), false)?.map(Value::Object))
        }
        _ => Ok(None),
    }
}

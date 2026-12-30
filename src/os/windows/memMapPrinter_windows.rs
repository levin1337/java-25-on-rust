//! Port of OpenJDK 25 HotSpot `os/windows/memMapPrinter_windows.cpp`.
//!
//! Walks the current process virtual address space via `VirtualQuery` and
//! formats each region's protection, state, type, and mapped image filename
//! (`GetModuleHandleExA` + `GetModuleFileNameA`).

use std::ffi::c_void;
use std::fmt::Write;

pub const MAX_REGIONS_RETURNED: usize = 1_000_000;

const MEM_COMMIT: u32 = 0x0000_1000;
const MEM_RESERVE: u32 = 0x0000_2000;
const MEM_FREE: u32 = 0x0001_0000;
const MEM_PRIVATE: u32 = 0x0002_0000;
const MEM_MAPPED: u32 = 0x0004_0000;
const MEM_IMAGE: u32 = 0x0100_0000;

const PAGE_READONLY: u32 = 0x02;
const PAGE_READWRITE: u32 = 0x04;
const PAGE_WRITECOPY: u32 = 0x08;
const PAGE_EXECUTE: u32 = 0x10;
const PAGE_EXECUTE_READ: u32 = 0x20;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const PAGE_EXECUTE_WRITECOPY: u32 = 0x80;
const PAGE_GUARD: u32 = 0x100;
const PAGE_NOCACHE: u32 = 0x200;
const PAGE_WRITECOMBINE: u32 = 0x400;

const GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS: u32 = 0x0000_0004;
const GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT: u32 = 0x0000_0002;

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct MemoryBasicInformation {
    pub base_address: usize,
    pub allocation_base: usize,
    pub allocation_protect: u32,
    pub partition_id: u16,
    pub region_size: usize,
    pub state: u32,
    pub protect: u32,
    pub type_: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn VirtualQuery(
        lp_address: *const c_void,
        lp_buffer: *mut MemoryBasicInformation,
        dw_length: usize,
    ) -> usize;
    fn GetModuleHandleExA(
        dw_flags: u32,
        lp_module_name: *const u8,
        ph_module: *mut *mut c_void,
    ) -> i32;
    fn GetModuleFileNameA(h_module: *mut c_void, lp_filename: *mut u8, n_size: u32) -> u32;
}

/// Decoded single memory mapping row (mirrors `MappingInfo` in `memMapPrinter_windows.cpp`).
#[derive(Debug, Clone)]
pub struct MappingInfo {
    pub base_address: usize,
    pub region_size: usize,
    pub allocation_protect: String,
    pub state: &'static str,
    pub protect: String,
    pub type_str: &'static str,
    pub file_name: String,
}

impl MappingInfo {
    pub fn from_mbi(mbi: &MemoryBasicInformation) -> Self {
        let mut file_name = String::new();
        if mbi.type_ == MEM_IMAGE && mbi.allocation_base != 0 {
            let mut hmod: *mut c_void = std::ptr::null_mut();
            let ok = unsafe {
                GetModuleHandleExA(
                    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS
                        | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                    mbi.allocation_base as *const u8,
                    &mut hmod,
                )
            };
            if ok != 0 && !hmod.is_null() {
                let mut buf = [0u8; 260];
                let len =
                    unsafe { GetModuleFileNameA(hmod, buf.as_mut_ptr(), buf.len() as u32) }
                        as usize;
                if len > 0 {
                    file_name = String::from_utf8_lossy(&buf[..len.min(buf.len())]).into_owned();
                }
            }
        }

        Self {
            base_address: mbi.base_address,
            region_size: mbi.region_size,
            allocation_protect: format_protect(mbi.allocation_protect),
            state: format_state(mbi.state),
            protect: format_protect(mbi.protect),
            type_str: format_type(mbi.type_, mbi.state),
            file_name,
        }
    }
}

pub fn format_protect(prot: u32) -> String {
    let r = if (prot
        & (PAGE_READONLY
            | PAGE_READWRITE
            | PAGE_EXECUTE_READ
            | PAGE_EXECUTE_READWRITE
            | PAGE_WRITECOPY
            | PAGE_EXECUTE_WRITECOPY))
        != 0
    {
        'r'
    } else {
        '-'
    };
    let w = if (prot
        & (PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY))
        != 0
    {
        'w'
    } else {
        '-'
    };
    let x = if (prot
        & (PAGE_EXECUTE | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY))
        != 0
    {
        'x'
    } else {
        '-'
    };
    let mut s = String::with_capacity(8);
    s.push(r);
    s.push(w);
    s.push(x);
    if (prot & (PAGE_WRITECOPY | PAGE_EXECUTE_WRITECOPY)) != 0 {
        s.push('c');
    }
    if (prot & PAGE_GUARD) != 0 {
        s.push('g');
    }
    if (prot & PAGE_NOCACHE) != 0 {
        s.push('n');
    }
    if (prot & PAGE_WRITECOMBINE) != 0 {
        s.push('W');
    }
    s
}

pub fn format_state(state: u32) -> &'static str {
    match state {
        MEM_COMMIT => "c",
        MEM_FREE => "f",
        MEM_RESERVE => "r",
        _ => "?",
    }
}

pub fn format_type(ty: u32, state: u32) -> &'static str {
    match ty {
        MEM_IMAGE => "img",
        MEM_MAPPED => "map",
        MEM_PRIVATE => "pvt",
        0 if state == MEM_FREE => "---",
        _ => "???",
    }
}

/// Port of HotSpot `MemMapPrinter::pd_print_all_mappings`.
pub struct MemMapPrinter;

impl MemMapPrinter {
    /// Collects up to `max_regions` virtual memory mappings of the current process.
    pub fn collect_mappings(max_regions: usize) -> Vec<MappingInfo> {
        let limit = max_regions.min(MAX_REGIONS_RETURNED);
        let mut results = Vec::new();
        let mut addr: usize = 0;

        for _ in 0..limit {
            let mut mbi = MemoryBasicInformation::default();
            let ret = unsafe {
                VirtualQuery(
                    addr as *const c_void,
                    &mut mbi,
                    std::mem::size_of::<MemoryBasicInformation>(),
                )
            };
            if ret == 0 || mbi.region_size == 0 {
                break;
            }
            if mbi.state != MEM_FREE {
                results.push(MappingInfo::from_mbi(&mbi));
            }
            match addr.checked_add(mbi.region_size) {
                Some(next) if next > addr => addr = next,
                _ => break,
            }
        }
        results
    }

    /// Formats the process virtual memory map as a table (mirrors `pd_print_all_mappings`).
    pub fn print_all_mappings(max_regions: usize) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "{:<18} {:<18} {:<12} {:<5} {:<7} {:<7} {:<4} {}",
            "from", "to", "size", "state", "prot", "aprot", "type", "file"
        );
        for m in Self::collect_mappings(max_regions) {
            let end = m.base_address.saturating_add(m.region_size);
            let _ = writeln!(
                out,
                "0x{:016x} 0x{:016x} {:<12} {:<5} {:<7} {:<7} {:<4} {}",
                m.base_address,
                end,
                m.region_size,
                m.state,
                m.protect,
                m.allocation_protect,
                m.type_str,
                m.file_name
            );
        }
        out
    }
}

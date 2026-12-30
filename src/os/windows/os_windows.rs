//! Port of OpenJDK 25 HotSpot `os/windows/os_windows.hpp`,
//! `os_windows.inline.hpp`, and `os_windows.cpp`.
//!
//! Real Win32 OS layer:
//! - Virtual memory (`VirtualAlloc` / `VirtualFree` / `VirtualProtect` / `VirtualQuery`)
//! - System geometry (`GetSystemInfo`, `GlobalMemoryStatusEx`, `GetActiveProcessorCount`,
//!   `GetProcessAffinityMask`, `GetLargePageMinimum`)
//! - OS version via `ntdll!RtlGetVersion`
//! - High-resolution timers (`QueryPerformanceFrequency`, `QueryPerformanceCounter`,
//!   `GetSystemTimeAsFileTime`)
//! - DLL loading (`LoadLibraryW`, `GetProcAddress`, `FreeLibrary`)
//! - Signal handling (`signal`), thread/process IDs, `Sleep`, `SwitchToThread`

use std::ffi::{CStr, CString, OsStr, c_char, c_void};
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::os_cpu::windows_x86::os_windows_x86::ContextX64;

use super::permitForbiddenFunctions_windows::permit_forbidden_function;

pub type Handle = *mut c_void;
pub type HModule = *mut c_void;
pub type Address = usize;
pub type SignalHandler = extern "C" fn(i32);

// Win32 memory constants (`winnt.h` / `memoryapi.h`)
pub const MEM_COMMIT: u32 = 0x0000_1000;
pub const MEM_RESERVE: u32 = 0x0000_2000;
pub const MEM_DECOMMIT: u32 = 0x0000_4000;
pub const MEM_RELEASE: u32 = 0x0000_8000;
pub const MEM_FREE: u32 = 0x0001_0000;

pub const PAGE_NOACCESS: u32 = 0x01;
pub const PAGE_READONLY: u32 = 0x02;
pub const PAGE_READWRITE: u32 = 0x04;
pub const PAGE_EXECUTE_READ: u32 = 0x20;
pub const PAGE_EXECUTE_READWRITE: u32 = 0x40;
pub const PAGE_GUARD: u32 = 0x100;

const ALL_PROCESSOR_GROUPS: u16 = 0xFFFF;
const FILETIME_UNIX_OFFSET_TICKS: i64 = 116_444_736_000_000_000;

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct SystemInfo {
    pub oem_id: u32,
    pub page_size: u32,
    pub min_app_address: usize,
    pub max_app_address: usize,
    pub active_processor_mask: usize,
    pub number_of_processors: u32,
    pub processor_type: u32,
    pub allocation_granularity: u32,
    pub processor_level: u16,
    pub processor_revision: u16,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct MemoryStatusEx {
    pub length: u32,
    pub memory_load: u32,
    pub total_phys: u64,
    pub avail_phys: u64,
    pub total_page_file: u64,
    pub avail_page_file: u64,
    pub total_virtual: u64,
    pub avail_virtual: u64,
    pub avail_extended_virtual: u64,
}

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

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct FileTime {
    pub low: u32,
    pub high: u32,
}

impl FileTime {
    #[inline]
    pub fn ticks(self) -> i64 {
        ((self.high as i64) << 32) | (self.low as i64)
    }
}

#[repr(C)]
pub struct OsVersionInfoExW {
    pub size: u32,
    pub major_version: u32,
    pub minor_version: u32,
    pub build_number: u32,
    pub platform_id: u32,
    pub csd_version: [u16; 128],
    pub service_pack_major: u16,
    pub service_pack_minor: u16,
    pub suite_mask: u16,
    pub product_type: u8,
    pub reserved: u8,
}

impl Default for OsVersionInfoExW {
    fn default() -> Self {
        Self {
            size: std::mem::size_of::<Self>() as u32,
            major_version: 0,
            minor_version: 0,
            build_number: 0,
            platform_id: 0,
            csd_version: [0; 128],
            service_pack_major: 0,
            service_pack_minor: 0,
            suite_mask: 0,
            product_type: 0,
            reserved: 0,
        }
    }
}

/// Mirrors `os::win32::mapping_info_t` (`os_windows.hpp`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MappingInfo {
    pub base: Address,
    pub size: usize,
    pub committed_size: usize,
    pub regions: usize,
}

/// Mirrors HotSpot `os::ProtType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtType {
    None,
    Read,
    ReadWrite,
    ReadExecute,
    ReadWriteExecute,
}

impl ProtType {
    #[inline]
    pub const fn to_win32(self) -> u32 {
        match self {
            Self::None => PAGE_NOACCESS,
            Self::Read => PAGE_READONLY,
            Self::ReadWrite => PAGE_READWRITE,
            Self::ReadExecute => PAGE_EXECUTE_READ,
            Self::ReadWriteExecute => PAGE_EXECUTE_READWRITE,
        }
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn VirtualAlloc(
        lp_address: *mut c_void,
        dw_size: usize,
        fl_allocation_type: u32,
        fl_protect: u32,
    ) -> *mut c_void;
    fn VirtualFree(lp_address: *mut c_void, dw_size: usize, dw_free_type: u32) -> i32;
    fn VirtualProtect(
        lp_address: *mut c_void,
        dw_size: usize,
        fl_new_protect: u32,
        lp_fl_old_protect: *mut u32,
    ) -> i32;
    fn VirtualQuery(
        lp_address: *const c_void,
        lp_buffer: *mut MemoryBasicInformation,
        dw_length: usize,
    ) -> usize;
    fn GetSystemInfo(lp_system_info: *mut SystemInfo);
    fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
    fn QueryPerformanceFrequency(lp_frequency: *mut i64) -> i32;
    fn QueryPerformanceCounter(lp_performance_count: *mut i64) -> i32;
    fn GetSystemTimeAsFileTime(lp_system_time_as_file_time: *mut FileTime);
    fn GetCurrentProcess() -> Handle;
    fn GetCurrentProcessId() -> u32;
    fn GetCurrentThreadId() -> u32;
    fn GetProcessAffinityMask(
        h_process: Handle,
        lp_process_affinity_mask: *mut usize,
        lp_system_affinity_mask: *mut usize,
    ) -> i32;
    fn GetActiveProcessorCount(group_number: u16) -> u32;
    fn GetLargePageMinimum() -> usize;
    fn LoadLibraryW(lp_lib_file_name: *const u16) -> HModule;
    fn FreeLibrary(h_lib_module: HModule) -> i32;
    fn GetProcAddress(h_module: HModule, lp_proc_name: *const c_char) -> *const c_void;
    fn Sleep(dw_milliseconds: u32);
    fn SwitchToThread() -> i32;
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn RtlGetVersion(lp_os_version_info: *mut OsVersionInfoExW) -> i32;
}

unsafe extern "C" {
    fn signal(sig: i32, func: usize) -> usize;
}

#[derive(Debug, Clone, Copy)]
struct Win32State {
    vm_page_size: usize,
    vm_allocation_granularity: usize,
    large_page_minimum: usize,
    processor_count: u32,
    processor_type: u32,
    processor_level: u16,
    physical_memory: u64,
    major_version: u32,
    minor_version: u32,
    build_number: u32,
    is_windows_server: bool,
    perf_frequency: i64,
    initial_perf_counter: i64,
}

static WIN32_STATE: OnceLock<Win32State> = OnceLock::new();
static PROCESSOR_GROUP_WARNING_DISPLAYED: AtomicBool = AtomicBool::new(false);
static JOB_OBJECT_WARNING_DISPLAYED: AtomicBool = AtomicBool::new(false);

fn init_win32_state() -> Win32State {
    let mut si = SystemInfo::default();
    unsafe {
        GetSystemInfo(&mut si);
    }

    let mut ms = MemoryStatusEx {
        length: std::mem::size_of::<MemoryStatusEx>() as u32,
        ..MemoryStatusEx::default()
    };
    unsafe {
        GlobalMemoryStatusEx(&mut ms);
    }

    let mut ver = OsVersionInfoExW::default();
    let _ = unsafe { RtlGetVersion(&mut ver) };
    let is_server = ver.product_type == 2 || ver.product_type == 3;

    let mut procs = 0u32;
    if ver.build_number >= 22000 || (ver.build_number >= 20348 && is_server) {
        procs = unsafe { GetActiveProcessorCount(ALL_PROCESSOR_GROUPS) };
    }
    if procs == 0 {
        procs = si.number_of_processors;
    }

    let mut freq: i64 = 1;
    let mut initial: i64 = 0;
    unsafe {
        if QueryPerformanceFrequency(&mut freq) == 0 || freq <= 0 {
            freq = 1;
        }
        QueryPerformanceCounter(&mut initial);
    }

    Win32State {
        vm_page_size: si.page_size as usize,
        vm_allocation_granularity: si.allocation_granularity as usize,
        large_page_minimum: unsafe { GetLargePageMinimum() },
        processor_count: procs,
        processor_type: si.processor_type,
        processor_level: si.processor_level,
        physical_memory: ms.total_phys,
        major_version: ver.major_version,
        minor_version: ver.minor_version,
        build_number: ver.build_number,
        is_windows_server: is_server,
        perf_frequency: freq,
        initial_perf_counter: initial,
    }
}

fn state() -> &'static Win32State {
    WIN32_STATE.get_or_init(init_win32_state)
}

extern "C" fn default_user_signal_handler(_sig: i32) {}

/// Port of HotSpot `os::win32` (`os_windows.hpp` / `os_windows.cpp`).
pub struct OsWin32;

impl OsWin32 {
    pub fn initialize_system_info() {
        let _ = state();
    }

    #[inline]
    pub fn windows_major_version() -> u32 {
        state().major_version
    }

    #[inline]
    pub fn windows_minor_version() -> u32 {
        state().minor_version
    }

    #[inline]
    pub fn windows_build_number() -> u32 {
        state().build_number
    }

    #[inline]
    pub fn is_windows_server() -> bool {
        state().is_windows_server
    }

    #[inline]
    pub fn is_windows_11_or_greater() -> bool {
        state().build_number >= 22000
    }

    #[inline]
    pub fn is_windows_server_2022_or_greater() -> bool {
        state().build_number >= 20348 && state().is_windows_server
    }

    #[inline]
    pub fn processor_type() -> u32 {
        state().processor_type
    }

    #[inline]
    pub fn processor_level() -> u16 {
        state().processor_level
    }

    #[inline]
    pub fn physical_memory() -> u64 {
        state().physical_memory
    }

    pub fn available_memory() -> Option<u64> {
        let mut ms = MemoryStatusEx {
            length: std::mem::size_of::<MemoryStatusEx>() as u32,
            ..MemoryStatusEx::default()
        };
        if unsafe { GlobalMemoryStatusEx(&mut ms) } != 0 {
            Some(ms.avail_phys)
        } else {
            None
        }
    }

    pub fn free_memory() -> Option<u64> {
        Self::available_memory()
    }

    #[inline]
    pub fn set_processor_group_warning_displayed(displayed: bool) {
        PROCESSOR_GROUP_WARNING_DISPLAYED.store(displayed, Ordering::Relaxed);
    }

    #[inline]
    pub fn processor_group_warning_displayed() -> bool {
        PROCESSOR_GROUP_WARNING_DISPLAYED.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn set_job_object_processor_group_warning_displayed(displayed: bool) {
        JOB_OBJECT_WARNING_DISPLAYED.store(displayed, Ordering::Relaxed);
    }

    #[inline]
    pub fn job_object_processor_group_warning_displayed() -> bool {
        JOB_OBJECT_WARNING_DISPLAYED.load(Ordering::Relaxed)
    }

    /// Mirrors `os::win32::find_mapping(address p, mapping_info_t* mapping_info)`.
    pub fn find_mapping(addr: Address) -> Option<MappingInfo> {
        let mut mbi = MemoryBasicInformation::default();
        let ret = unsafe {
            VirtualQuery(
                addr as *const c_void,
                &mut mbi,
                std::mem::size_of::<MemoryBasicInformation>(),
            )
        };
        if ret == 0 || mbi.state == MEM_FREE {
            return None;
        }
        let alloc_base = mbi.allocation_base;
        let mut cur = alloc_base;
        let mut total_size = 0usize;
        let mut committed_size = 0usize;
        let mut regions = 0usize;

        loop {
            let mut probe = MemoryBasicInformation::default();
            let q = unsafe {
                VirtualQuery(
                    cur as *const c_void,
                    &mut probe,
                    std::mem::size_of::<MemoryBasicInformation>(),
                )
            };
            if q == 0 || probe.allocation_base != alloc_base || probe.state == MEM_FREE {
                break;
            }
            total_size = total_size.saturating_add(probe.region_size);
            if probe.state == MEM_COMMIT {
                committed_size = committed_size.saturating_add(probe.region_size);
            }
            regions += 1;
            match cur.checked_add(probe.region_size) {
                Some(next) if next > cur => cur = next,
                _ => break,
            }
        }

        Some(MappingInfo {
            base: alloc_base,
            size: total_size,
            committed_size,
            regions,
        })
    }

    /// Mirrors `os::win32::install_signal_handler(int sig, signal_handler_t handler)`.
    pub fn install_signal_handler(sig: i32, handler: Option<SignalHandler>) -> *mut c_void {
        let func_addr = handler.map(|f| f as usize).unwrap_or(0);
        let prev = unsafe { signal(sig, func_addr) };
        prev as *mut c_void
    }

    /// Mirrors `os::win32::user_handler()`.
    #[inline]
    pub fn user_handler() -> *mut c_void {
        (default_user_signal_handler as SignalHandler) as *mut c_void
    }

    #[inline]
    pub fn user_handler_fn() -> SignalHandler {
        default_user_signal_handler
    }

    /// Mirrors `os::win32::context_set_pc(CONTEXT* uc, address pc)`.
    #[inline]
    pub fn context_set_pc(uc: &mut ContextX64, pc: Address) {
        uc.rip = pc as u64;
    }

    /// Mirrors `os::win32::load_Windows_dll`.
    pub fn load_windows_dll(name: &str) -> io::Result<HModule> {
        let wide: Vec<u16> = OsStr::new(name)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let h = unsafe { LoadLibraryW(wide.as_ptr()) };
        if h.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(h)
        }
    }
}

/// Port of HotSpot `os` namespace for Windows (`os_windows.cpp` / `os_windows.inline.hpp`).
pub struct Os;

impl Os {
    pub fn init() {
        OsWin32::initialize_system_info();
    }

    // -- Inline predicates (`os_windows.inline.hpp`) -------------------------

    #[inline]
    pub const fn zero_page_read_protected() -> bool {
        true
    }

    #[inline]
    pub const fn uses_stack_guard_pages() -> bool {
        true
    }

    #[inline]
    pub const fn must_commit_stack_guard_pages() -> bool {
        true
    }

    #[inline]
    pub const fn numa_has_group_homing() -> bool {
        false
    }

    #[inline]
    pub const fn can_trim_native_heap() -> bool {
        false
    }

    // -- Page & system geometry ----------------------------------------------

    #[inline]
    pub fn vm_page_size() -> usize {
        state().vm_page_size
    }

    #[inline]
    pub fn vm_allocation_granularity() -> usize {
        state().vm_allocation_granularity
    }

    #[inline]
    pub fn large_page_minimum() -> usize {
        state().large_page_minimum
    }

    #[inline]
    pub fn processor_count() -> u32 {
        state().processor_count
    }

    pub fn active_processor_count() -> u32 {
        let mut proc_mask: usize = 0;
        let mut sys_mask: usize = 0;
        if unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut proc_mask, &mut sys_mask) }
            != 0
        {
            let ones = proc_mask.count_ones();
            if ones > 0 {
                return ones;
            }
        }
        Self::processor_count()
    }

    #[inline]
    pub fn physical_memory() -> u64 {
        state().physical_memory
    }

    #[inline]
    pub fn available_memory() -> Option<u64> {
        OsWin32::available_memory()
    }

    // -- Virtual memory (`VirtualAlloc` / `VirtualFree` / `VirtualProtect`) --

    /// Mirrors `os::pd_reserve_memory(size_t bytes, ...)`.
    pub fn reserve_memory(bytes: usize, requested_addr: Option<Address>) -> io::Result<Address> {
        let base = requested_addr.unwrap_or(0) as *mut c_void;
        let ptr = unsafe { VirtualAlloc(base, bytes, MEM_RESERVE, PAGE_NOACCESS) };
        if ptr.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(ptr as Address)
        }
    }

    /// Mirrors `os::pd_commit_memory(char* addr, size_t bytes, bool executable)`.
    pub fn commit_memory(addr: Address, bytes: usize, executable: bool) -> io::Result<()> {
        let prot = if executable {
            PAGE_EXECUTE_READWRITE
        } else {
            PAGE_READWRITE
        };
        let ptr = unsafe { VirtualAlloc(addr as *mut c_void, bytes, MEM_COMMIT, prot) };
        if ptr.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// Mirrors `os::pd_uncommit_memory(char* addr, size_t bytes)`.
    pub fn uncommit_memory(addr: Address, bytes: usize) -> io::Result<()> {
        let ok = unsafe { VirtualFree(addr as *mut c_void, bytes, MEM_DECOMMIT) };
        if ok == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// Mirrors `os::pd_release_memory(char* addr, size_t bytes)`.
    pub fn release_memory(addr: Address) -> io::Result<()> {
        let ok = unsafe { VirtualFree(addr as *mut c_void, 0, MEM_RELEASE) };
        if ok == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// Mirrors `os::protect_memory(char* addr, size_t bytes, ProtType prot)`.
    pub fn protect_memory(addr: Address, bytes: usize, prot: ProtType) -> io::Result<()> {
        let mut old: u32 = 0;
        let ok =
            unsafe { VirtualProtect(addr as *mut c_void, bytes, prot.to_win32(), &mut old) };
        if ok == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// Mirrors `os::guard_memory(char* addr, size_t bytes)`.
    pub fn guard_memory(addr: Address, bytes: usize) -> io::Result<()> {
        let mut old: u32 = 0;
        let ok = unsafe {
            VirtualProtect(
                addr as *mut c_void,
                bytes,
                PAGE_READWRITE | PAGE_GUARD,
                &mut old,
            )
        };
        if ok == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// Mirrors `os::unguard_memory(char* addr, size_t bytes)`.
    pub fn unguard_memory(addr: Address, bytes: usize) -> io::Result<()> {
        Self::protect_memory(addr, bytes, ProtType::ReadWrite)
    }

    // -- Timers --------------------------------------------------------------

    #[inline]
    pub fn elapsed_frequency() -> i64 {
        state().perf_frequency
    }

    pub fn elapsed_counter() -> i64 {
        let st = state();
        let mut count: i64 = 0;
        unsafe {
            QueryPerformanceCounter(&mut count);
        }
        count.saturating_sub(st.initial_perf_counter)
    }

    pub fn elapsed_time() -> f64 {
        Self::elapsed_counter() as f64 / Self::elapsed_frequency() as f64
    }

    pub fn java_time_nanos() -> i64 {
        let freq = Self::elapsed_frequency();
        let mut count: i64 = 0;
        unsafe {
            QueryPerformanceCounter(&mut count);
        }
        ((count as i128 * 1_000_000_000i128) / freq as i128) as i64
    }

    pub fn java_time_millis() -> i64 {
        let mut ft = FileTime::default();
        unsafe {
            GetSystemTimeAsFileTime(&mut ft);
        }
        (ft.ticks() - FILETIME_UNIX_OFFSET_TICKS) / 10_000
    }

    pub fn java_time_system_utc() -> (i64, i64) {
        let mut ft = FileTime::default();
        unsafe {
            GetSystemTimeAsFileTime(&mut ft);
        }
        let raw = ft.ticks() - FILETIME_UNIX_OFFSET_TICKS;
        let secs = raw / 10_000_000;
        let rem_ticks = raw - secs * 10_000_000;
        (secs, rem_ticks * 100)
    }

    // -- Process / thread / DLL helpers --------------------------------------

    #[inline]
    pub fn current_process_id() -> u32 {
        unsafe { GetCurrentProcessId() }
    }

    #[inline]
    pub fn current_thread_id() -> u32 {
        unsafe { GetCurrentThreadId() }
    }

    #[inline]
    pub fn sleep_ms(millis: u32) {
        unsafe {
            Sleep(millis);
        }
    }

    #[inline]
    pub fn naked_yield() {
        unsafe {
            SwitchToThread();
        }
    }

    pub fn dll_load(path: &str) -> io::Result<HModule> {
        OsWin32::load_windows_dll(path)
    }

    pub fn dll_lookup(handle: HModule, symbol: &str) -> Option<*const c_void> {
        let c_sym = CString::new(symbol).ok()?;
        let ptr = unsafe { GetProcAddress(handle, c_sym.as_ptr()) };
        if ptr.is_null() { None } else { Some(ptr) }
    }

    pub fn dll_lookup_cstr(handle: HModule, symbol: &CStr) -> Option<*const c_void> {
        let ptr = unsafe { GetProcAddress(handle, symbol.as_ptr()) };
        if ptr.is_null() { None } else { Some(ptr) }
    }

    pub fn dll_unload(handle: HModule) -> bool {
        if handle.is_null() {
            return false;
        }
        unsafe { FreeLibrary(handle) != 0 }
    }

    pub fn realpath(path: &Path) -> Option<PathBuf> {
        permit_forbidden_function::fullpath(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_os_windows_memory_reserve_commit_protect_release() {
        Os::init();
        let page = Os::vm_page_size();
        assert!(page >= 4096);
        assert!(Os::vm_allocation_granularity() >= page);
        assert!(Os::processor_count() >= 1);
        assert!(Os::active_processor_count() >= 1);
        assert!(Os::physical_memory() > 0);
        assert!(OsWin32::windows_major_version() >= 10);

        let size = page * 4;
        let base = Os::reserve_memory(size, None).expect("VirtualAlloc MEM_RESERVE");
        assert_ne!(base, 0);

        // Commit first 2 pages and write/read through them
        Os::commit_memory(base, page * 2, false).expect("VirtualAlloc MEM_COMMIT");
        unsafe {
            let p = base as *mut u64;
            *p = 0x1122_3344_5566_7788;
            assert_eq!(*p, 0x1122_3344_5566_7788);
        }

        // Verify find_mapping reports the allocation
        let mi = OsWin32::find_mapping(base).expect("find_mapping");
        assert_eq!(mi.base, base);
        assert_eq!(mi.size, size);
        assert_eq!(mi.committed_size, page * 2);

        // Protect read-only, then uncommit and release
        Os::protect_memory(base, page * 2, ProtType::Read).expect("VirtualProtect");
        unsafe {
            assert_eq!(*(base as *const u64), 0x1122_3344_5566_7788);
        }
        Os::uncommit_memory(base, page * 2).expect("MEM_DECOMMIT");
        Os::release_memory(base).expect("MEM_RELEASE");
    }

    #[test]
    fn test_os_windows_timers_and_ids() {
        Os::init();
        let n1 = Os::java_time_nanos();
        let n2 = Os::java_time_nanos();
        assert!(n2 >= n1);
        assert!(Os::java_time_millis() > 1_500_000_000_000);
        assert!(Os::current_process_id() > 0);
        assert!(Os::current_thread_id() > 0);
    }
}

//! Port of OpenJDK 25 HotSpot `os/windows/iphlp_interface.hpp` and
//! `iphlp_interface.cpp`.
//!
//! Reference-counted dynamic loader for `iphlpapi.dll` (`GetIfTable2`, `FreeMibTable`).

use std::ffi::{c_char, c_void};
use std::sync::Mutex;

pub type HModule = *mut c_void;

type FnGetIfTable2 = unsafe extern "system" fn(*mut *mut c_void) -> u32;
type FnFreeMibTable = unsafe extern "system" fn(*mut c_void);

const ERROR_PROC_NOT_FOUND: u32 = 127;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(lp_lib_file_name: *const c_char) -> HModule;
    fn FreeLibrary(h_lib_module: HModule) -> i32;
    fn GetProcAddress(h_module: HModule, lp_proc_name: *const c_char) -> *const c_void;
}

struct IphlpState {
    ref_count: usize,
    module: HModule,
    get_if_table2: Option<FnGetIfTable2>,
    free_mib_table: Option<FnFreeMibTable>,
}

unsafe impl Send for IphlpState {}

static STATE: Mutex<IphlpState> = Mutex::new(IphlpState {
    ref_count: 0,
    module: std::ptr::null_mut(),
    get_if_table2: None,
    free_mib_table: None,
});

/// Port of HotSpot `IphlpDll` (`iphlp_interface.hpp`).
pub struct IphlpDll;

impl IphlpDll {
    /// Mirrors `IphlpDll::IphlpAttach()`.
    pub fn iphlp_attach() -> bool {
        let mut st = STATE.lock().unwrap();
        if st.ref_count == 0 {
            let module = unsafe { LoadLibraryA(b"iphlpapi.dll\0".as_ptr() as *const c_char) };
            if module.is_null() {
                return false;
            }
            let p_get = unsafe { GetProcAddress(module, b"GetIfTable2\0".as_ptr() as *const c_char) };
            let p_free =
                unsafe { GetProcAddress(module, b"FreeMibTable\0".as_ptr() as *const c_char) };
            if p_get.is_null() || p_free.is_null() {
                unsafe {
                    FreeLibrary(module);
                }
                return false;
            }
            st.module = module;
            st.get_if_table2 = Some(unsafe {
                std::mem::transmute::<*const c_void, FnGetIfTable2>(p_get)
            });
            st.free_mib_table = Some(unsafe {
                std::mem::transmute::<*const c_void, FnFreeMibTable>(p_free)
            });
        }
        st.ref_count += 1;
        true
    }

    /// Mirrors `IphlpDll::IphlpDetach()`.
    pub fn iphlp_detach() -> bool {
        let mut st = STATE.lock().unwrap();
        if st.ref_count == 0 {
            return false;
        }
        st.ref_count -= 1;
        if st.ref_count == 0 && !st.module.is_null() {
            unsafe {
                FreeLibrary(st.module);
            }
            st.module = std::ptr::null_mut();
            st.get_if_table2 = None;
            st.free_mib_table = None;
        }
        true
    }

    /// Mirrors `IphlpDll::GetIfTable2(PMIB_IF_TABLE2*)`.
    pub unsafe fn get_if_table2(table: *mut *mut c_void) -> u32 {
        let st = STATE.lock().unwrap();
        match st.get_if_table2 {
            Some(f) => unsafe { f(table) },
            None => ERROR_PROC_NOT_FOUND,
        }
    }

    /// Mirrors `IphlpDll::FreeMibTable(PVOID)`.
    pub unsafe fn free_mib_table(memory: *mut c_void) -> u32 {
        let st = STATE.lock().unwrap();
        match st.free_mib_table {
            Some(f) => {
                unsafe { f(memory) };
                0
            }
            None => ERROR_PROC_NOT_FOUND,
        }
    }
}

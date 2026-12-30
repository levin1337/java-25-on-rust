//! Port of OpenJDK 25 HotSpot `os/windows/pdh_interface.hpp` and
//! `pdh_interface.cpp`.
//!
//! Reference-counted dynamic loader for Windows Performance Data Helper (`pdh.dll`).

use std::ffi::{CString, c_char, c_void};
use std::sync::Mutex;

pub type HModule = *mut c_void;
pub type HQuery = *mut c_void;
pub type HCounter = *mut c_void;
pub type PdhStatus = i32;

pub const ERROR_SUCCESS: PdhStatus = 0;
pub const PDH_FMT_LONG: u32 = 0x0000_0100;
pub const PDH_FMT_DOUBLE: u32 = 0x0000_0200;
pub const PDH_FMT_LARGE: u32 = 0x0000_0400;
pub const PDH_CSTATUS_NO_COUNTER: PdhStatus = 0xC000_0BB9u32 as i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub union PdhFmtCounterValueUnion {
    pub long_value: i32,
    pub double_value: f64,
    pub large_value: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PdhFmtCounterValue {
    pub c_status: u32,
    pub value: PdhFmtCounterValueUnion,
}

impl Default for PdhFmtCounterValue {
    fn default() -> Self {
        Self {
            c_status: 0,
            value: PdhFmtCounterValueUnion { large_value: 0 },
        }
    }
}

type FnPdhOpenQueryW = unsafe extern "system" fn(*const u16, usize, *mut HQuery) -> PdhStatus;
type FnPdhCloseQuery = unsafe extern "system" fn(HQuery) -> PdhStatus;
type FnPdhAddCounterA =
    unsafe extern "system" fn(HQuery, *const c_char, usize, *mut HCounter) -> PdhStatus;
type FnPdhRemoveCounter = unsafe extern "system" fn(HCounter) -> PdhStatus;
type FnPdhCollectQueryData = unsafe extern "system" fn(HQuery) -> PdhStatus;
type FnPdhGetFormattedCounterValue =
    unsafe extern "system" fn(HCounter, u32, *mut u32, *mut PdhFmtCounterValue) -> PdhStatus;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(lp_lib_file_name: *const c_char) -> HModule;
    fn FreeLibrary(h_lib_module: HModule) -> i32;
    fn GetProcAddress(h_module: HModule, lp_proc_name: *const c_char) -> *const c_void;
}

struct PdhState {
    ref_count: usize,
    module: HModule,
    open_query: Option<FnPdhOpenQueryW>,
    close_query: Option<FnPdhCloseQuery>,
    add_counter: Option<FnPdhAddCounterA>,
    remove_counter: Option<FnPdhRemoveCounter>,
    collect_query_data: Option<FnPdhCollectQueryData>,
    get_formatted_counter_value: Option<FnPdhGetFormattedCounterValue>,
}

unsafe impl Send for PdhState {}

static STATE: Mutex<PdhState> = Mutex::new(PdhState {
    ref_count: 0,
    module: std::ptr::null_mut(),
    open_query: None,
    close_query: None,
    add_counter: None,
    remove_counter: None,
    collect_query_data: None,
    get_formatted_counter_value: None,
});

unsafe fn resolve<T: Copy>(module: HModule, name: &[u8]) -> Option<T> {
    let p = unsafe { GetProcAddress(module, name.as_ptr() as *const c_char) };
    if p.is_null() {
        None
    } else {
        Some(unsafe { std::mem::transmute_copy::<*const c_void, T>(&p) })
    }
}

/// Port of HotSpot `PdhDll` (`pdh_interface.hpp`).
pub struct PdhDll;

impl PdhDll {
    /// Mirrors `PdhDll::PdhAttach()`.
    pub fn pdh_attach() -> bool {
        let mut st = STATE.lock().unwrap();
        if st.ref_count == 0 {
            let module = unsafe { LoadLibraryA(b"pdh.dll\0".as_ptr() as *const c_char) };
            if module.is_null() {
                return false;
            }
            unsafe {
                st.open_query = resolve(module, b"PdhOpenQueryW\0");
                st.close_query = resolve(module, b"PdhCloseQuery\0");
                st.add_counter = resolve(module, b"PdhAddCounterA\0");
                st.remove_counter = resolve(module, b"PdhRemoveCounter\0");
                st.collect_query_data = resolve(module, b"PdhCollectQueryData\0");
                st.get_formatted_counter_value = resolve(module, b"PdhGetFormattedCounterValue\0");
            }
            if st.open_query.is_none() || st.close_query.is_none() {
                unsafe {
                    FreeLibrary(module);
                }
                return false;
            }
            st.module = module;
        }
        st.ref_count += 1;
        true
    }

    /// Mirrors `PdhDll::PdhDetach()`.
    pub fn pdh_detach() -> bool {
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
            st.open_query = None;
            st.close_query = None;
            st.add_counter = None;
            st.remove_counter = None;
            st.collect_query_data = None;
            st.get_formatted_counter_value = None;
        }
        true
    }

    #[inline]
    pub fn pdh_status_fail(status: PdhStatus) -> bool {
        status != ERROR_SUCCESS
    }

    pub fn pdh_open_query() -> Result<HQuery, PdhStatus> {
        let st = STATE.lock().unwrap();
        let f = st.open_query.ok_or(PDH_CSTATUS_NO_COUNTER)?;
        let mut query: HQuery = std::ptr::null_mut();
        let status = unsafe { f(std::ptr::null(), 0, &mut query) };
        if Self::pdh_status_fail(status) {
            Err(status)
        } else {
            Ok(query)
        }
    }

    pub fn pdh_close_query(query: HQuery) -> PdhStatus {
        let st = STATE.lock().unwrap();
        match st.close_query {
            Some(f) => unsafe { f(query) },
            None => PDH_CSTATUS_NO_COUNTER,
        }
    }

    pub fn pdh_add_counter(query: HQuery, path: &str) -> Result<HCounter, PdhStatus> {
        let st = STATE.lock().unwrap();
        let f = st.add_counter.ok_or(PDH_CSTATUS_NO_COUNTER)?;
        let c_path = CString::new(path).map_err(|_| PDH_CSTATUS_NO_COUNTER)?;
        let mut counter: HCounter = std::ptr::null_mut();
        let status = unsafe { f(query, c_path.as_ptr(), 0, &mut counter) };
        if Self::pdh_status_fail(status) {
            Err(status)
        } else {
            Ok(counter)
        }
    }

    pub fn pdh_remove_counter(counter: HCounter) -> PdhStatus {
        let st = STATE.lock().unwrap();
        match st.remove_counter {
            Some(f) => unsafe { f(counter) },
            None => PDH_CSTATUS_NO_COUNTER,
        }
    }

    pub fn pdh_collect_query_data(query: HQuery) -> PdhStatus {
        let st = STATE.lock().unwrap();
        match st.collect_query_data {
            Some(f) => unsafe { f(query) },
            None => PDH_CSTATUS_NO_COUNTER,
        }
    }

    pub fn pdh_get_formatted_counter_value(
        counter: HCounter,
        format: u32,
    ) -> Result<PdhFmtCounterValue, PdhStatus> {
        let st = STATE.lock().unwrap();
        let f = st.get_formatted_counter_value.ok_or(PDH_CSTATUS_NO_COUNTER)?;
        let mut val = PdhFmtCounterValue::default();
        let mut ty: u32 = 0;
        let status = unsafe { f(counter, format, &mut ty, &mut val) };
        if Self::pdh_status_fail(status) {
            Err(status)
        } else {
            Ok(val)
        }
    }
}

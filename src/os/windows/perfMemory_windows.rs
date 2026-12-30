//! Port of OpenJDK 25 HotSpot `os/windows/perfMemory_windows.cpp`.
//!
//! Real Windows shared-memory backing for `hsperfdata_<user>/<pid>` via
//! `CreateFileW`, `CreateFileMappingW`, `MapViewOfFile`, and `UnmapViewOfFile`.

use std::ffi::c_void;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

pub type Handle = *mut c_void;

const INVALID_HANDLE_VALUE: Handle = (-1isize) as Handle;
const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const FILE_SHARE_READ: u32 = 0x0000_0001;
const FILE_SHARE_WRITE: u32 = 0x0000_0002;
const FILE_SHARE_DELETE: u32 = 0x0000_0004;
const CREATE_ALWAYS: u32 = 2;
const OPEN_EXISTING: u32 = 3;
const FILE_ATTRIBUTE_NORMAL: u32 = 0x0000_0080;
const PAGE_READONLY: u32 = 0x02;
const PAGE_READWRITE: u32 = 0x04;
const FILE_MAP_READ: u32 = 0x0004;
const FILE_MAP_ALL_ACCESS: u32 = 0x000F_001F;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateFileW(
        lp_file_name: *const u16,
        dw_desired_access: u32,
        dw_share_mode: u32,
        lp_security_attributes: *mut c_void,
        dw_creation_disposition: u32,
        dw_flags_and_attributes: u32,
        h_template_file: Handle,
    ) -> Handle;
    fn CreateFileMappingW(
        h_file: Handle,
        lp_file_mapping_attributes: *mut c_void,
        fl_protect: u32,
        dw_maximum_size_high: u32,
        dw_maximum_size_low: u32,
        lp_name: *const u16,
    ) -> Handle;
    fn MapViewOfFile(
        h_file_mapping_object: Handle,
        dw_desired_access: u32,
        dw_file_offset_high: u32,
        dw_file_offset_low: u32,
        dw_number_of_bytes_to_map: usize,
    ) -> *mut c_void;
    fn UnmapViewOfFile(lp_base_address: *const c_void) -> i32;
    fn CloseHandle(h_object: Handle) -> i32;
    fn GetFileSizeEx(h_file: Handle, lp_file_size: *mut i64) -> i32;
    fn GetCurrentProcessId() -> u32;
}

/// Active mapped hsperfdata shared memory region.
pub struct PerfMemoryRegion {
    pub base: *mut u8,
    pub size: usize,
    pub backing_file: Option<PathBuf>,
    file_handle: Handle,
    mapping_handle: Handle,
}

unsafe impl Send for PerfMemoryRegion {}
unsafe impl Sync for PerfMemoryRegion {}

impl Drop for PerfMemoryRegion {
    fn drop(&mut self) {
        if !self.base.is_null() {
            unsafe {
                UnmapViewOfFile(self.base as *const c_void);
            }
            self.base = std::ptr::null_mut();
        }
        if !self.mapping_handle.is_null() {
            unsafe {
                CloseHandle(self.mapping_handle);
            }
            self.mapping_handle = std::ptr::null_mut();
        }
        if self.file_handle != INVALID_HANDLE_VALUE && !self.file_handle.is_null() {
            unsafe {
                CloseHandle(self.file_handle);
            }
            self.file_handle = INVALID_HANDLE_VALUE;
        }
    }
}

/// Port of HotSpot `PerfMemory` Windows implementation (`perfMemory_windows.cpp`).
pub struct PerfMemoryWindows;

impl PerfMemoryWindows {
    /// Returns the per-user hsperfdata directory (`%TEMP%\hsperfdata_<user>`).
    pub fn get_user_tmp_dir(user: Option<&str>) -> PathBuf {
        let tmp = std::env::temp_dir();
        let uname = user
            .map(ToString::to_string)
            .or_else(|| std::env::var("USERNAME").ok())
            .unwrap_or_else(|| "unknown".to_string());
        tmp.join(format!("hsperfdata_{}", uname))
    }

    /// Returns the hsperfdata file path for a given PID.
    pub fn get_sharedmem_filename(user: Option<&str>, pid: u32) -> PathBuf {
        Self::get_user_tmp_dir(user).join(pid.to_string())
    }

    /// Mirrors `PerfMemory::create_memory_region(size_t size)`.
    pub fn create_memory_region(size: usize, shared: bool) -> io::Result<PerfMemoryRegion> {
        let pid = unsafe { GetCurrentProcessId() };
        let (file_handle, backing_file) = if shared {
            let dir = Self::get_user_tmp_dir(None);
            std::fs::create_dir_all(&dir)?;
            let path = dir.join(pid.to_string());
            let wide: Vec<u16> = path
                .as_os_str()
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let h = unsafe {
                CreateFileW(
                    wide.as_ptr(),
                    GENERIC_READ | GENERIC_WRITE,
                    FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                    std::ptr::null_mut(),
                    CREATE_ALWAYS,
                    FILE_ATTRIBUTE_NORMAL,
                    std::ptr::null_mut(),
                )
            };
            if h == INVALID_HANDLE_VALUE || h.is_null() {
                return Err(io::Error::last_os_error());
            }
            (h, Some(path))
        } else {
            (INVALID_HANDLE_VALUE, None)
        };

        let size_u64 = size as u64;
        let mapping = unsafe {
            CreateFileMappingW(
                file_handle,
                std::ptr::null_mut(),
                PAGE_READWRITE,
                (size_u64 >> 32) as u32,
                size_u64 as u32,
                std::ptr::null(),
            )
        };
        if mapping.is_null() {
            if file_handle != INVALID_HANDLE_VALUE {
                unsafe {
                    CloseHandle(file_handle);
                }
            }
            return Err(io::Error::last_os_error());
        }

        let view = unsafe { MapViewOfFile(mapping, FILE_MAP_ALL_ACCESS, 0, 0, size) };
        if view.is_null() {
            unsafe {
                CloseHandle(mapping);
                if file_handle != INVALID_HANDLE_VALUE {
                    CloseHandle(file_handle);
                }
            }
            return Err(io::Error::last_os_error());
        }

        Ok(PerfMemoryRegion {
            base: view as *mut u8,
            size,
            backing_file,
            file_handle,
            mapping_handle: mapping,
        })
    }

    /// Mirrors `PerfMemory::attach(const char* user, int vmid, ...)`.
    pub fn attach(user: Option<&str>, pid: u32) -> io::Result<PerfMemoryRegion> {
        let path = Self::get_sharedmem_filename(user, pid);
        Self::attach_file(&path)
    }

    /// Maps an existing hsperfdata file read-only.
    pub fn attach_file(path: &Path) -> io::Result<PerfMemoryRegion> {
        let wide: Vec<u16> = path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let file_handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_READ,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                std::ptr::null_mut(),
            )
        };
        if file_handle == INVALID_HANDLE_VALUE || file_handle.is_null() {
            return Err(io::Error::last_os_error());
        }

        let mut file_size: i64 = 0;
        if unsafe { GetFileSizeEx(file_handle, &mut file_size) } == 0 || file_size <= 0 {
            unsafe {
                CloseHandle(file_handle);
            }
            return Err(io::Error::last_os_error());
        }

        let mapping = unsafe {
            CreateFileMappingW(
                file_handle,
                std::ptr::null_mut(),
                PAGE_READONLY,
                0,
                0,
                std::ptr::null(),
            )
        };
        if mapping.is_null() {
            unsafe {
                CloseHandle(file_handle);
            }
            return Err(io::Error::last_os_error());
        }

        let size = file_size as usize;
        let view = unsafe { MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, size) };
        if view.is_null() {
            unsafe {
                CloseHandle(mapping);
                CloseHandle(file_handle);
            }
            return Err(io::Error::last_os_error());
        }

        Ok(PerfMemoryRegion {
            base: view as *mut u8,
            size,
            backing_file: Some(path.to_path_buf()),
            file_handle,
            mapping_handle: mapping,
        })
    }

    /// Mirrors `PerfMemory::delete_memory_region()`.
    pub fn delete_memory_region(region: PerfMemoryRegion) {
        let backing = region.backing_file.clone();
        drop(region);
        if let Some(path) = backing {
            let _ = std::fs::remove_file(path);
        }
    }
}

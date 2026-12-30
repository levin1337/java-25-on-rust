//! Port of OpenJDK 25 HotSpot `os/windows/permitForbiddenFunctions_windows.hpp`.
//!
//! Controlled wrapper around Windows path canonicalization (`_fullpath` /
//! `GetFullPathNameW`) used by `os::realpath`.

use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetFullPathNameW(
        lp_file_name: *const u16,
        n_buffer_length: u32,
        lp_buffer: *mut u16,
        lp_file_part: *mut *mut u16,
    ) -> u32;
}

/// Mirrors `namespace permit_forbidden_function` (`permitForbiddenFunctions_windows.hpp`).
pub mod permit_forbidden_function {
    use super::*;

    /// Safe Rust equivalent of `permit_forbidden_function::_fullpath` backed by
    /// Win32 `GetFullPathNameW`.
    pub fn fullpath(rel_path: &Path) -> Option<PathBuf> {
        let wide: Vec<u16> = rel_path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let needed = unsafe {
            GetFullPathNameW(
                wide.as_ptr(),
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if needed == 0 {
            return None;
        }
        let mut buf = vec![0u16; needed as usize];
        let written = unsafe {
            GetFullPathNameW(
                wide.as_ptr(),
                buf.len() as u32,
                buf.as_mut_ptr(),
                std::ptr::null_mut(),
            )
        };
        if written == 0 || (written as usize) >= buf.len() {
            return None;
        }
        Some(PathBuf::from(OsString::from_wide(&buf[..written as usize])))
    }
}

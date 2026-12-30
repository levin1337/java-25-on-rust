//! Port of OpenJDK 25 HotSpot `os/windows/globals_windows.hpp`.
//!
//! Windows-specific runtime flags and platform-dependent default values.

use std::sync::atomic::{AtomicBool, Ordering};

pub const G: usize = 1024 * 1024 * 1024;

// Windows-specific product flags (RUNTIME_OS_FLAGS)
pub static UseAllWindowsProcessorGroups: AtomicBool = AtomicBool::new(false);
pub static EnableAllLargePageSizesForWindows: AtomicBool = AtomicBool::new(false);
pub static UseOSErrorReporting: AtomicBool = AtomicBool::new(false);

// Windows-specific default values (define_pd_global)
pub const PreTouchParallelChunkSize: usize = 1 * G;
pub const UseLargePages: bool = false;
pub const UseLargePagesIndividualAllocation: bool = true;
pub const UseThreadPriorities: bool = true;

#[inline]
pub fn use_all_windows_processor_groups() -> bool {
    UseAllWindowsProcessorGroups.load(Ordering::Relaxed)
}

#[inline]
pub fn enable_all_large_page_sizes_for_windows() -> bool {
    EnableAllLargePageSizesForWindows.load(Ordering::Relaxed)
}

#[inline]
pub fn use_os_error_reporting() -> bool {
    UseOSErrorReporting.load(Ordering::Relaxed)
}

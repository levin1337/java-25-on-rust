//! Port of OpenJDK 25 HotSpot `src/hotspot/os_cpu/`.
//!
//! OS + CPU specific platform layer.

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
pub mod windows_x86;

#[cfg(not(all(target_os = "windows", target_arch = "x86_64")))]
pub mod windows_x86;

//! Port of OpenJDK 25 HotSpot `src/hotspot/os/`.
//!
//! OS-specific platform layer.

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(not(target_os = "windows"))]
pub mod windows;

//! Port of OpenJDK 25 HotSpot `src/hotspot/os_cpu/windows_x86/`.
//!
//! Windows x86_64 OS+CPU primitives: atomics, memory ordering, atomic copies,
//! prefetch, platform globals, SEH/context helpers, JavaThread x86_64 hooks,
//! assembler helpers, x64 unwind structures, and CPUID feature detection.

pub mod assembler_windows_x86;
pub mod atomic_windows_x86;
pub mod copy_windows_x86;
pub mod globals_windows_x86;
pub mod javaThread_windows_x86;
pub mod orderAccess_windows_x86;
pub mod os_windows_x86;
pub mod prefetch_windows_x86;
pub mod unwind_windows_x86;
pub mod vm_version_windows_x86;

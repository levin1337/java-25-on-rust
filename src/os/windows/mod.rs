//! Port of OpenJDK 25 HotSpot `src/hotspot/os/windows/`.
//!
//! 1:1 Rust port of every Windows OS unit in HotSpot.

pub mod attachListener_windows;
pub mod c1_globals_windows;
pub mod c2_globals_windows;
pub mod decoder_windows;
pub mod forbiddenFunctions_windows;
pub mod globals_windows;
pub mod iphlp_interface;
pub mod jvm_windows;
pub mod memMapPrinter_windows;
pub mod mutex_windows;
pub mod osThread_windows;
pub mod os_perf_windows;
pub mod os_windows;
pub mod park_windows;
pub mod pdh_interface;
pub mod perfMemory_windows;
pub mod permitForbiddenFunctions_windows;
pub mod safefetch_windows;
pub mod semaphore_windows;
pub mod sharedRuntimeRem;
pub mod symbolengine;
pub mod systemMemoryBarrier_windows;
pub mod threadCrashProtection_windows;
pub mod threadLocalStorage_windows;
pub mod vmError_windows;
pub mod vmStructs_windows;
pub mod windbghelp;

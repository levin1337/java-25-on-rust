//! Port of OpenJDK 25 HotSpot `os_cpu/windows_x86/globals_windows_x86.hpp`.
//!
//! Default values for platform-dependent flags used by the runtime system on
//! Windows x86_64.

pub const K: usize = 1024;
pub const M: usize = K * K;
pub const G: usize = M * K;

/// Default stack size on Windows (0 => use system/executable default: 1 MB on x64).
pub const ThreadStackSize: isize = 0;

/// Default VM thread stack size (0 => use system default).
pub const VMThreadStackSize: isize = 0;

/// Default compiler thread stack size (1024 KB in debug/assert builds, 0 in release).
#[cfg(debug_assertions)]
pub const CompilerThreadStackSize: isize = 1024;
#[cfg(not(debug_assertions))]
pub const CompilerThreadStackSize: isize = 0;

/// Stack slack for JVM_InvokeMethod.
pub const JVMInvokeMethodSlack: usize = 8192;

/// Minimum heap base address on 64-bit platforms for UseCompressedOops (2 GiB).
pub const HeapBaseMinAddress: usize = 2 * G;

/// Standard x86_64 ABI stack alignment in bytes.
pub const StackAlignmentInBytes: usize = 16;

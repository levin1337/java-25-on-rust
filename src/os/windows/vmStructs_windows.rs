//! Port of OpenJDK 25 HotSpot `os/windows/vmStructs_windows.hpp`.
//!
//! OS-specific field and type descriptors exposed to the Serviceability Agent.

use super::osThread_windows::{Handle, ThreadId};

/// Descriptor for a single VMStructs OS field entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VmStructOsEntry {
    pub type_name: &'static str,
    pub field_name: &'static str,
    pub field_type: &'static str,
    pub size: usize,
}

/// Mirrors `VM_STRUCTS_OS` in `vmStructs_windows.hpp`.
pub const VM_STRUCTS_OS_ENTRIES: &[VmStructOsEntry] = &[
    VmStructOsEntry {
        type_name: "OSThread",
        field_name: "_thread_id",
        field_type: "OSThread::thread_id_t",
        size: std::mem::size_of::<ThreadId>(),
    },
    VmStructOsEntry {
        type_name: "OSThread",
        field_name: "_thread_handle",
        field_type: "HANDLE",
        size: std::mem::size_of::<Handle>(),
    },
];

/// Mirrors `VM_TYPES_OS` in `vmStructs_windows.hpp`.
pub const VM_TYPES_OS: &[(&str, usize, bool)] = &[
    ("OSThread::thread_id_t", std::mem::size_of::<ThreadId>(), true),
];

//! Port of OpenJDK 25 HotSpot `os/windows/forbiddenFunctions_windows.hpp`.
//!
//! Catalog of Windows CRT functions forbidden in HotSpot code along with their
//! safe replacements (`os::realpath`, `os::snprintf`).

/// Record of a forbidden Windows CRT function and its recommended replacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForbiddenFunction {
    pub name: &'static str,
    pub replacement: &'static str,
    pub reason: &'static str,
}

/// Mirrors `FORBID_IMPORTED_C_FUNCTION` / `FORBID_C_FUNCTION` entries in
/// `forbiddenFunctions_windows.hpp`.
pub const FORBIDDEN_WINDOWS_FUNCTIONS: &[ForbiddenFunction] = &[
    ForbiddenFunction {
        name: "_fullpath",
        replacement: "os::realpath",
        reason: "_fullpath with a null first argument mallocs a string for the result",
    },
    ForbiddenFunction {
        name: "_snprintf",
        replacement: "os::snprintf",
        reason: "_snprintf does NOT null terminate if the output would exceed the buffer size",
    },
];

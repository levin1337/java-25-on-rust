//! Port of OpenJDK 25 HotSpot `os_cpu/windows_x86/unwind_windows_x86.hpp`.
//!
//! Windows x64 Structured Exception Handling (SEH) unwind metadata structures
//! (`UNWIND_INFO_EH_ONLY`, `RUNTIME_FUNCTION`) registered via `RtlAddFunctionTable`.

/// `UNW_FLAG_NHANDLER` (no exception or termination handler).
pub const UNW_FLAG_NHANDLER: u8 = 0x0;
/// `UNW_FLAG_EHANDLER` (function has an exception handler).
pub const UNW_FLAG_EHANDLER: u8 = 0x1;
/// `UNW_FLAG_UHANDLER` (function has a termination handler).
pub const UNW_FLAG_UHANDLER: u8 = 0x2;
/// `UNW_FLAG_CHAININFO` (function entry is chained).
pub const UNW_FLAG_CHAININFO: u8 = 0x4;

/// Windows x64 `UNWIND_INFO_EH_ONLY` structure (`unwind_windows_x86.hpp`).
///
/// Layout matches MSVC bitfields:
/// - byte 0: `Version: 3` (bits 0..=2) | `Flags: 5` (bits 3..=7)
/// - byte 1: `SizeOfProlog`
/// - byte 2: `CountOfCodes`
/// - byte 3: `FrameRegister: 4` (bits 0..=3) | `FrameOffset: 4` (bits 4..=7)
/// - bytes 4..8: `ExceptionHandler` (RVA from image/code-area base)
/// - bytes 8..12: `ExceptionData[0]`
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnwindInfoEhOnly {
    pub version_and_flags: u8,
    pub size_of_prolog: u8,
    pub count_of_codes: u8,
    pub frame_register_and_offset: u8,
    pub exception_handler: u32,
    pub exception_data: [u32; 1],
}

impl UnwindInfoEhOnly {
    #[inline]
    pub const fn new_eh_only(exception_handler_rva: u32) -> Self {
        Self {
            version_and_flags: (1 & 0x07) | ((UNW_FLAG_EHANDLER & 0x1F) << 3),
            size_of_prolog: 0,
            count_of_codes: 0,
            frame_register_and_offset: 0,
            exception_handler: exception_handler_rva,
            exception_data: [0],
        }
    }

    #[inline]
    pub const fn version(&self) -> u8 {
        self.version_and_flags & 0x07
    }

    #[inline]
    pub const fn flags(&self) -> u8 {
        (self.version_and_flags >> 3) & 0x1F
    }

    #[inline]
    pub const fn frame_register(&self) -> u8 {
        self.frame_register_and_offset & 0x0F
    }

    #[inline]
    pub const fn frame_offset(&self) -> u8 {
        (self.frame_register_and_offset >> 4) & 0x0F
    }
}

/// Windows x64 `RUNTIME_FUNCTION` (`winnt.h` / `unwind_windows_x86.hpp`).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RuntimeFunction {
    pub begin_address: u32,
    pub end_address: u32,
    pub unwind_data: u32,
}

/// `DynamicCodeData` from `os_windows_x86.cpp` — placed inside the CodeCache
/// so all RVAs are relative to the registered code area base.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DynamicCodeData {
    pub exception_handler_instr: [u8; 16],
    pub rt: RuntimeFunction,
    pub unw: UnwindInfoEhOnly,
}

impl Default for DynamicCodeData {
    fn default() -> Self {
        Self {
            exception_handler_instr: [0xCC; 16],
            rt: RuntimeFunction::default(),
            unw: UnwindInfoEhOnly::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unwind_structs_layout() {
        assert_eq!(std::mem::size_of::<UnwindInfoEhOnly>(), 12);
        assert_eq!(std::mem::size_of::<RuntimeFunction>(), 12);
        assert_eq!(std::mem::size_of::<DynamicCodeData>(), 40);

        let unw = UnwindInfoEhOnly::new_eh_only(0x100);
        assert_eq!(unw.version(), 1);
        assert_eq!(unw.flags(), UNW_FLAG_EHANDLER);
        assert_eq!(unw.exception_handler, 0x100);
    }
}

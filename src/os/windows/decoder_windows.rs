//! Port of OpenJDK 25 HotSpot `os/windows/decoder_windows.cpp`.
//!
//! Native address-to-symbol decoder delegating to `SymbolEngine` and `WindowsDbgHelp`.

use std::ffi::c_void;

use super::symbolengine::SymbolEngine;
use super::windbghelp::WindowsDbgHelp;

/// Port of HotSpot `Decoder` for Windows (`decoder_windows.cpp`).
pub struct Decoder;

impl Decoder {
    /// Mirrors `Decoder::decode(address addr, ..., bool demangle)`.
    #[inline]
    pub fn decode(addr: *const c_void, demangle: bool) -> Option<(String, usize)> {
        SymbolEngine::decode(addr, demangle)
    }

    /// Mirrors `Decoder::get_source_info(address pc, ...)`.
    #[inline]
    pub fn get_source_info(pc: *const c_void) -> Option<(String, u32)> {
        SymbolEngine::get_source_info(pc)
    }

    /// Mirrors `Decoder::demangle(const char* symbol, ...)`.
    #[inline]
    pub fn demangle(symbol: &str) -> Option<String> {
        SymbolEngine::demangle(symbol)
    }

    /// Mirrors `Decoder::print_state_on(outputStream* st)`.
    pub fn state_string() -> String {
        format!(
            "{}\n{}",
            WindowsDbgHelp::state_string(),
            SymbolEngine::state_string()
        )
    }
}

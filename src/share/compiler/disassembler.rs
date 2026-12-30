/*
 * Port of OpenJDK 25 HotSpot Disassembler
 * (share/compiler/disassembler.hpp / disassembler.cpp)
 */

use super::abstractDisassembler::AbstractDisassembler;

/// Port of HotSpot `Disassembler` (falls back to `AbstractDisassembler` hex dump when `hsdis` is absent).
pub struct Disassembler;

impl Disassembler {
    pub fn is_active() -> bool {
        false
    }

    pub fn decode(code: &[u8], base_addr: usize) -> String {
        AbstractDisassembler::decode_abstract(code, base_addr)
    }
}

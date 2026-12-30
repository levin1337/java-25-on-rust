/*
 * Port of OpenJDK 25 HotSpot opto/c2_MacroAssembler
 * (share/opto/c2_MacroAssembler.hpp + cpu/x86/c2_MacroAssembler_x86.cpp)
 */

use crate::share::asm::macro_assembler::MacroAssembler;

/// C2-specialized macro assembler (`C2_MacroAssembler`).
pub struct C2MacroAssembler {
    pub masm: MacroAssembler,
}

impl C2MacroAssembler {
    pub fn new(masm: MacroAssembler) -> Self {
        Self { masm }
    }
}

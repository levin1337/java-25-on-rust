/*
 * Port of OpenJDK 25 HotSpot c1_MacroAssembler
 * (share/c1/c1_MacroAssembler.hpp + cpu/x86/c1_MacroAssembler_x86.cpp)
 */

use crate::share::asm::macro_assembler::MacroAssembler;

/// C1 macro assembler wrapping `MacroAssembler` (`C1_MacroAssembler`).
pub struct C1MacroAssembler {
    masm: MacroAssembler,
}

impl C1MacroAssembler {
    pub fn new(masm: MacroAssembler) -> Self {
        Self { masm }
    }

    pub fn masm(&self) -> &MacroAssembler {
        &self.masm
    }

    pub fn masm_mut(&mut self) -> &mut MacroAssembler {
        &mut self.masm
    }

    pub fn build_frame(&mut self, frame_size_in_bytes: usize) {
        let _ = self.masm.build_frame(frame_size_in_bytes);
    }

    pub fn remove_frame(&mut self) {
        let _ = self.masm.remove_frame();
    }

    pub fn code_bytes(&self) -> &[u8] {
        self.masm.asm.code.insts.code()
    }
}

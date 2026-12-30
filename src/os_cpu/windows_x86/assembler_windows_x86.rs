//! Port of OpenJDK 25 HotSpot `os_cpu/windows_x86/assembler_windows_x86.cpp`.
//!
//! Windows x86_64 assembler helpers (breakpoint trap `int3` and code buffer emission).

/// Opcode for x86/x86_64 software breakpoint (`INT 3`).
pub const INT3_OPCODE: u8 = 0xCC;

/// Opcode for x86/x86_64 `NOP`.
pub const NOP_OPCODE: u8 = 0x90;

/// Port of Windows-specific `MacroAssembler` helpers.
pub struct MacroAssemblerWindowsX86;

impl MacroAssemblerWindowsX86 {
    /// Mirrors `MacroAssembler::int3()`: emits `0xCC` into `code_buf`.
    #[inline]
    pub fn int3(code_buf: &mut Vec<u8>) {
        code_buf.push(INT3_OPCODE);
    }

    /// Emits a 12-byte absolute jump sequence on x86_64:
    /// `mov r10, imm64` (`49 BA <imm64>`) + `jmp r10` (`41 FF E2`).
    /// Used by `os::win32::register_code_area` for the CodeCache SEH trampoline.
    pub fn emit_far_jump_r10(buf: &mut [u8; 16], target: usize) {
        buf.fill(INT3_OPCODE);
        buf[0] = 0x49; // REX.WB
        buf[1] = 0xBA; // MOV r10, imm64
        buf[2..10].copy_from_slice(&(target as u64).to_le_bytes());
        buf[10] = 0x41; // REX.B
        buf[11] = 0xFF; // JMP r/m64
        buf[12] = 0xE2; // ModRM: reg=/4, rm=r10
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_int3_and_far_jump() {
        let mut buf = Vec::new();
        MacroAssemblerWindowsX86::int3(&mut buf);
        assert_eq!(buf, vec![0xCC]);

        let mut tramp = [0u8; 16];
        MacroAssemblerWindowsX86::emit_far_jump_r10(&mut tramp, 0x0000_7FF6_1234_5678);
        assert_eq!(tramp[0], 0x49);
        assert_eq!(tramp[1], 0xBA);
        assert_eq!(
            u64::from_le_bytes(tramp[2..10].try_into().unwrap()),
            0x0000_7FF6_1234_5678
        );
        assert_eq!(&tramp[10..13], &[0x41, 0xFF, 0xE2]);
    }
}

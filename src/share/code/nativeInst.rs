/*
 * Port of OpenJDK 25 HotSpot NativeInstruction / NativeCall / NativeJump
 * (share/code/nativeInst.hpp + cpu/x86/nativeInst_x86.hpp)
 */

/// x86_64 native instruction patch helpers (`NativeInstruction`, `NativeCall`, `NativeJump`).
pub struct NativeInstruction;

impl NativeInstruction {
    pub const NOP_OPCODE: u8 = 0x90;
    pub const CALL_REL32_OPCODE: u8 = 0xE8;
    pub const JMP_REL32_OPCODE: u8 = 0xE9;
    pub const INT3_OPCODE: u8 = 0xCC;

    pub fn is_call_at(code: &[u8], offset: usize) -> bool {
        code.get(offset) == Some(&Self::CALL_REL32_OPCODE)
    }

    pub fn is_jump_at(code: &[u8], offset: usize) -> bool {
        code.get(offset) == Some(&Self::JMP_REL32_OPCODE)
    }

    pub fn is_nop_at(code: &[u8], offset: usize) -> bool {
        code.get(offset) == Some(&Self::NOP_OPCODE)
    }

    /// Decode rel32 target offset for a 5-byte `call rel32` or `jmp rel32` at `offset`.
    pub fn rel32_destination(code: &[u8], offset: usize) -> Option<isize> {
        let slice = code.get(offset + 1..offset + 5)?;
        let disp = i32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]);
        Some((offset as isize) + 5 + (disp as isize))
    }

    /// Patch a 5-byte `call rel32` / `jmp rel32` displacement in-place.
    pub fn set_rel32_destination(code: &mut [u8], offset: usize, target: isize) -> bool {
        if offset + 5 > code.len() {
            return false;
        }
        let disp = target - ((offset as isize) + 5);
        if disp < i32::MIN as isize || disp > i32::MAX as isize {
            return false;
        }
        let bytes = (disp as i32).to_le_bytes();
        code[offset + 1..offset + 5].copy_from_slice(&bytes);
        true
    }
}

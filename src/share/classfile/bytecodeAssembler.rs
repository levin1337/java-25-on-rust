/*
 * Port of OpenJDK 25 HotSpot BytecodeAssembler
 * (share/classfile/bytecodeAssembler.hpp / bytecodeAssembler.cpp)
 *
 * Synthetic JVM bytecode emitter used for default-method overpass methods.
 */

/// Port of HotSpot `BytecodeAssembler`.
#[derive(Clone, Debug, Default)]
pub struct BytecodeAssembler {
    code: Vec<u8>,
}

impl BytecodeAssembler {
    pub fn new() -> Self {
        Self { code: Vec::new() }
    }

    pub fn aload(&mut self, index: u32) {
        match index {
            0..=3 => self.code.push(0x2a + index as u8),
            4..=255 => {
                self.code.push(0x19);
                self.code.push(index as u8);
            }
            _ => {
                self.code.push(0xc4);
                self.code.push(0x19);
                self.code.extend_from_slice(&(index as u16).to_be_bytes());
            }
        }
    }

    pub fn iload(&mut self, index: u32) {
        match index {
            0..=3 => self.code.push(0x1a + index as u8),
            _ => {
                self.code.push(0x15);
                self.code.push(index as u8);
            }
        }
    }

    pub fn dup(&mut self) {
        self.code.push(0x59);
    }

    pub fn new_obj(&mut self, cp_index: u16) {
        self.code.push(0xbb);
        self.code.extend_from_slice(&cp_index.to_be_bytes());
    }

    pub fn ldc(&mut self, cp_index: u16) {
        if cp_index <= 255 {
            self.code.push(0x12);
            self.code.push(cp_index as u8);
        } else {
            self.code.push(0x13);
            self.code.extend_from_slice(&cp_index.to_be_bytes());
        }
    }

    pub fn invokespecial(&mut self, cp_index: u16) {
        self.code.push(0xb7);
        self.code.extend_from_slice(&cp_index.to_be_bytes());
    }

    pub fn invokevirtual(&mut self, cp_index: u16) {
        self.code.push(0xb6);
        self.code.extend_from_slice(&cp_index.to_be_bytes());
    }

    pub fn invokeinterface(&mut self, cp_index: u16, count: u8) {
        self.code.push(0xb9);
        self.code.extend_from_slice(&cp_index.to_be_bytes());
        self.code.push(count);
        self.code.push(0);
    }

    pub fn athrow(&mut self) {
        self.code.push(0xbf);
    }

    pub fn areturn(&mut self) {
        self.code.push(0xb0);
    }

    pub fn return_void(&mut self) {
        self.code.push(0xb1);
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.code
    }

    pub fn bytes(&self) -> &[u8] {
        &self.code
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytecode_assembler_emits_throw_overpass() {
        let mut ba = BytecodeAssembler::new();
        ba.new_obj(3);
        ba.dup();
        ba.ldc(5);
        ba.invokespecial(7);
        ba.athrow();
        assert_eq!(ba.bytes(), &[0xbb, 0, 3, 0x59, 0x12, 5, 0xb7, 0, 7, 0xbf]);
    }
}

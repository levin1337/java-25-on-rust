/*
 * Port of OpenJDK 25 HotSpot AbstractDisassembler
 * (share/compiler/abstractDisassembler.hpp / abstractDisassembler.cpp)
 */

/// Hex/annotated machine-code dumper (`AbstractDisassembler`).
pub struct AbstractDisassembler;

impl AbstractDisassembler {
    pub fn decode_abstract(code: &[u8], base_addr: usize) -> String {
        let mut out = String::new();
        for (i, chunk) in code.chunks(16).enumerate() {
            out.push_str(&format!("  0x{:016x}: ", base_addr + i * 16));
            for b in chunk {
                out.push_str(&format!("{:02x} ", b));
            }
            out.push('\n');
        }
        out
    }
}

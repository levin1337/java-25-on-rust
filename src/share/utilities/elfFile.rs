/*
 * Port of OpenJDK 25 HotSpot ElfFile
 * (share/utilities/elfFile.hpp / elfFile.cpp)
 */

/// ELF64 binary header/section reader (`ElfFile`, used on POSIX/ELF targets).
#[derive(Clone, Debug, Default)]
pub struct ElfFile {
    pub path: String,
    pub valid: bool,
}

impl ElfFile {
    pub const ELF_MAGIC: [u8; 4] = [0x7F, b'E', b'L', b'F'];

    pub fn is_elf_header(bytes: &[u8]) -> bool {
        bytes.len() >= 4 && bytes[..4] == Self::ELF_MAGIC
    }
}

/*
 * Port of OpenJDK 25 HotSpot ElfDecoder
 * (share/utilities/decoder_elf.hpp / decoder_elf.cpp)
 */

/// ELF symbol decoder (`ElfDecoder`).
pub struct ElfDecoder;

impl ElfDecoder {
    pub fn decode(_addr: usize) -> Option<String> {
        None
    }
}

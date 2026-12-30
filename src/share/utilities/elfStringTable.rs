/*
 * Port of OpenJDK 25 HotSpot ElfStringTable
 * (share/utilities/elfStringTable.hpp / elfStringTable.cpp)
 */

/// ELF `.strtab` lookup helper (`ElfStringTable`).
#[derive(Clone, Debug, Default)]
pub struct ElfStringTable {
    data: Vec<u8>,
}

impl ElfStringTable {
    pub fn new(data: Vec<u8>) -> Self {
        Self { data }
    }

    pub fn string_at(&self, offset: usize) -> Option<&str> {
        let slice = self.data.get(offset..)?;
        let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
        std::str::from_utf8(&slice[..end]).ok()
    }
}

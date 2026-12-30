/*
 * Port of OpenJDK 25 HotSpot ElfSymbolTable
 * (share/utilities/elfSymbolTable.hpp / elfSymbolTable.cpp)
 */

/// ELF symbol entry (`ElfSymbolTable`).
#[derive(Clone, Debug)]
pub struct ElfSymbolEntry {
    pub name: String,
    pub addr: u64,
    pub size: u64,
}

#[derive(Clone, Debug, Default)]
pub struct ElfSymbolTable {
    symbols: Vec<ElfSymbolEntry>,
}

impl ElfSymbolTable {
    pub fn lookup(&self, pc: u64) -> Option<(&str, u64)> {
        for s in &self.symbols {
            if pc >= s.addr && pc < s.addr + s.size {
                return Some((&s.name, pc - s.addr));
            }
        }
        None
    }
}

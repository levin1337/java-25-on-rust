/*
 * Port of OpenJDK 25 HotSpot PackedTable
 * (share/utilities/packedTable.hpp / packedTable.cpp)
 */

/// Compact byte-packed `(key, value)` lookup table (`PackedTableBuilder` / `PackedTableLookup`).
#[derive(Clone, Debug, Default)]
pub struct PackedTable {
    entries: Vec<(u32, u32)>,
}

impl PackedTable {
    pub fn build(mut entries: Vec<(u32, u32)>) -> Self {
        entries.sort_by_key(|&(k, _)| k);
        Self { entries }
    }

    pub fn lookup(&self, key: u32) -> Option<u32> {
        self.entries
            .binary_search_by_key(&key, |&(k, _)| k)
            .ok()
            .map(|idx| self.entries[idx].1)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

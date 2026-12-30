/*
 * Port of OpenJDK 25 HotSpot opto/constantTable
 * (share/opto/constantTable.hpp / constantTable.cpp)
 */

/// Constant embedded in the nmethod constant section (`ConstantTable::Constant`).
#[derive(Clone, Debug, PartialEq)]
pub enum ConstantEntry {
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Address(usize),
}

/// Port of HotSpot C2 `ConstantTable`.
#[derive(Clone, Debug, Default)]
pub struct ConstantTable {
    entries: Vec<(ConstantEntry, usize)>,
    size: usize,
}

impl ConstantTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, entry: ConstantEntry) -> usize {
        if let Some(&(_, off)) = self.entries.iter().find(|(e, _)| e == &entry) {
            return off;
        }
        let sz = match entry {
            ConstantEntry::Int(_) | ConstantEntry::Float(_) => 4,
            _ => 8,
        };
        let aligned = (self.size + sz - 1) & !(sz - 1);
        self.entries.push((entry, aligned));
        self.size = aligned + sz;
        aligned
    }

    pub fn size(&self) -> usize {
        self.size
    }
}

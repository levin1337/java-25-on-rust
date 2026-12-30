/*
 * Port of OpenJDK 25 HotSpot AOTCodeCache
 * (share/code/aotCodeCache.hpp / aotCodeCache.cpp)
 */

use std::collections::HashMap;

/// AOT code entry kind (`AOTCodeEntry::Kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AOTCodeEntryKind {
    None,
    Adapter,
    Stub,
    SharedBlob,
    C1Blob,
    C2Blob,
}

/// Entry stored inside the OpenJDK 25 AOT Code Cache.
#[derive(Clone, Debug)]
pub struct AOTCodeEntry {
    pub kind: AOTCodeEntryKind,
    pub id: u32,
    pub name: String,
    pub code: Vec<u8>,
}

/// Port of HotSpot 25 `AOTCodeCache`.
#[derive(Clone, Debug, Default)]
pub struct AOTCodeCache {
    for_dump: bool,
    for_use: bool,
    entries: HashMap<String, AOTCodeEntry>,
}

impl AOTCodeCache {
    pub fn new(for_dump: bool, for_use: bool) -> Self {
        Self {
            for_dump,
            for_use,
            entries: HashMap::new(),
        }
    }

    pub fn is_dumping(&self) -> bool {
        self.for_dump
    }

    pub fn is_using(&self) -> bool {
        self.for_use
    }

    pub fn store_code(&mut self, entry: AOTCodeEntry) {
        self.entries.insert(entry.name.clone(), entry);
    }

    pub fn load_code(&self, name: &str) -> Option<&AOTCodeEntry> {
        self.entries.get(name)
    }

    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }
}

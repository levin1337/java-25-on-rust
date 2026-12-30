/*
 * Port of OpenJDK 25 HotSpot c1_ValueMap (Local & Global Value Numbering)
 * (share/c1/c1_ValueMap.hpp / c1_ValueMap.cpp)
 */

use std::collections::HashMap;

/// Entry stored inside `ValueMap` (`ValueMapEntry`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueMapEntry {
    pub hash: u64,
    pub value_id: usize,
    pub nesting: usize,
    pub is_memory_load: bool,
    pub field_offset: Option<i32>,
    pub is_array_load: bool,
}

/// Scoped hash table for C1 Local/Global Value Numbering (`ValueMap`).
#[derive(Clone, Debug, Default)]
pub struct ValueMap {
    entries: HashMap<u64, Vec<ValueMapEntry>>,
    nesting: usize,
}

impl ValueMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn increase_nesting(&mut self) {
        self.nesting += 1;
    }

    pub fn nesting(&self) -> usize {
        self.nesting
    }

    /// Find an existing congruent value by hash or insert `entry`, returning the canonical `value_id`.
    pub fn find_insert(&mut self, mut entry: ValueMapEntry) -> usize {
        entry.nesting = self.nesting;
        let bucket = self.entries.entry(entry.hash).or_default();
        if let Some(existing) = bucket.first() {
            return existing.value_id;
        }
        let id = entry.value_id;
        bucket.push(entry);
        id
    }

    pub fn kill_memory(&mut self) {
        for bucket in self.entries.values_mut() {
            bucket.retain(|e| !e.is_memory_load);
        }
        self.entries.retain(|_, b| !b.is_empty());
    }

    pub fn kill_field(&mut self, offset: i32) {
        for bucket in self.entries.values_mut() {
            bucket.retain(|e| e.field_offset != Some(offset));
        }
        self.entries.retain(|_, b| !b.is_empty());
    }

    pub fn kill_array(&mut self) {
        for bucket in self.entries.values_mut() {
            bucket.retain(|e| !e.is_array_load);
        }
        self.entries.retain(|_, b| !b.is_empty());
    }

    pub fn kill_all(&mut self) {
        self.entries.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.values().map(|b| b.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_map_dedup_and_kill_memory() {
        let mut vm = ValueMap::new();
        let id1 = vm.find_insert(ValueMapEntry {
            hash: 0xAA,
            value_id: 1,
            nesting: 0,
            is_memory_load: true,
            field_offset: Some(16),
            is_array_load: false,
        });
        let id2 = vm.find_insert(ValueMapEntry {
            hash: 0xAA,
            value_id: 2,
            nesting: 0,
            is_memory_load: true,
            field_offset: Some(16),
            is_array_load: false,
        });
        assert_eq!(id1, 1);
        assert_eq!(id2, 1);
        vm.kill_field(16);
        assert!(vm.is_empty());
    }
}

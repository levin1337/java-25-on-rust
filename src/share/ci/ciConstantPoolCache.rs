/*
 * Port of OpenJDK 25 HotSpot ciConstantPoolCache
 * (share/ci/ciConstantPoolCache.hpp / ciConstantPoolCache.cpp)
 */

use std::collections::HashMap;

/// Per-compilation cache of resolved constant pool entries (`ciConstantPoolCache`).
#[derive(Clone, Debug, Default)]
pub struct CiConstantPoolCache {
    keys: HashMap<i32, usize>,
}

impl CiConstantPoolCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, index: i32) -> Option<usize> {
        self.keys.get(&index).copied()
    }

    pub fn insert(&mut self, index: i32, elem: usize) {
        self.keys.insert(index, elem);
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
}

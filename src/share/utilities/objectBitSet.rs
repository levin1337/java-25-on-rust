/*
 * Port of OpenJDK 25 HotSpot ObjectBitSet
 * (share/utilities/objectBitSet.hpp)
 */

use std::collections::HashSet;

/// Sparse object-address mark set (`ObjectBitSet`).
#[derive(Clone, Debug, Default)]
pub struct ObjectBitSet {
    marked: HashSet<usize>,
}

impl ObjectBitSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mark_obj(&mut self, oop_addr: usize) {
        self.marked.insert(oop_addr);
    }

    pub fn is_marked(&self, oop_addr: usize) -> bool {
        self.marked.contains(&oop_addr)
    }

    pub fn clear(&mut self) {
        self.marked.clear();
    }
}

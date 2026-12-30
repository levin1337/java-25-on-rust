/*
 * Port of OpenJDK 25 HotSpot opto/indexSet
 * (share/opto/indexSet.hpp / indexSet.cpp)
 */

use std::collections::BTreeSet;

/// Sparse bit-block integer set used by C2 IFG & liveness (`IndexSet`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexSet {
    elems: BTreeSet<u32>,
}

impl IndexSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, elem: u32) -> bool {
        self.elems.insert(elem)
    }

    pub fn remove(&mut self, elem: u32) -> bool {
        self.elems.remove(&elem)
    }

    pub fn member(&self, elem: u32) -> bool {
        self.elems.contains(&elem)
    }

    pub fn count(&self) -> usize {
        self.elems.len()
    }

    pub fn is_empty(&self) -> bool {
        self.elems.is_empty()
    }

    pub fn clear(&mut self) {
        self.elems.clear();
    }

    pub fn iter(&self) -> std::collections::btree_set::Iter<'_, u32> {
        self.elems.iter()
    }
}

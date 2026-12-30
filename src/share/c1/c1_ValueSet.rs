/*
 * Port of OpenJDK 25 HotSpot c1_ValueSet
 * (share/c1/c1_ValueSet.hpp)
 */

/// Compact bitset over HIR instruction IDs (`ValueSet`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ValueSet {
    bits: Vec<u64>,
}

impl ValueSet {
    pub fn new(capacity: usize) -> Self {
        Self {
            bits: vec![0; capacity.div_ceil(64)],
        }
    }

    pub fn put(&mut self, id: usize) {
        let w = id / 64;
        if w >= self.bits.len() {
            self.bits.resize(w + 1, 0);
        }
        self.bits[w] |= 1u64 << (id % 64);
    }

    pub fn remove(&mut self, id: usize) {
        let w = id / 64;
        if w < self.bits.len() {
            self.bits[w] &= !(1u64 << (id % 64));
        }
    }

    pub fn contains(&self, id: usize) -> bool {
        let w = id / 64;
        w < self.bits.len() && (self.bits[w] & (1u64 << (id % 64))) != 0
    }

    pub fn clear(&mut self) {
        self.bits.fill(0);
    }

    pub fn set_union(&mut self, other: &Self) {
        if other.bits.len() > self.bits.len() {
            self.bits.resize(other.bits.len(), 0);
        }
        for (a, &b) in self.bits.iter_mut().zip(other.bits.iter()) {
            *a |= b;
        }
    }
}

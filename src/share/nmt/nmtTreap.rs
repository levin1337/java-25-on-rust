/*
 * Port of OpenJDK 25 HotSpot Treap (NMT ordered map)
 * (share/nmt/nmtTreap.hpp)
 */

use std::collections::BTreeMap;

/// Ordered key-value map mirroring HotSpot 25's `Treap` (`nmtTreap.hpp`).
#[derive(Clone, Debug)]
pub struct NmtTreap<K: Ord, V> {
    map: BTreeMap<K, V>,
}

impl<K: Ord, V> Default for NmtTreap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord, V> NmtTreap<K, V> {
    pub fn new() -> Self {
        Self {
            map: BTreeMap::new(),
        }
    }

    pub fn upsert(&mut self, key: K, value: V) {
        self.map.insert(key, value);
    }

    pub fn find(&self, key: &K) -> Option<&V> {
        self.map.get(key)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.map.remove(key)
    }

    pub fn closest_leq(&self, key: &K) -> Option<(&K, &V)> {
        self.map.range(..=key).next_back()
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

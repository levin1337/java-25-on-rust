/*
 * Port of OpenJDK 25 HotSpot ResourceHashtable
 * (share/utilities/resourceHash.hpp)
 */

use std::collections::HashMap;
use std::hash::Hash;

/// Arena/resource-allocated hash table (`ResourceHashtable<K, V>`).
#[derive(Clone, Debug)]
pub struct ResourceHashtable<K, V> {
    map: HashMap<K, V>,
}

impl<K: Eq + Hash, V> Default for ResourceHashtable<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash, V> ResourceHashtable<K, V> {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    pub fn put(&mut self, key: K, value: V) -> bool {
        self.map.insert(key, value).is_none()
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.map.get(key)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.map.get_mut(key)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.map.remove(key)
    }

    pub fn number_of_entries(&self) -> usize {
        self.map.len()
    }
}

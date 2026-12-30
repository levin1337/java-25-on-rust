/*
 * Port of OpenJDK 25 HotSpot ConcurrentHashTable
 * (share/utilities/concurrentHashTable.hpp)
 */

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::RwLock;

/// Thread-safe hash table mirroring HotSpot `ConcurrentHashTable`.
pub struct ConcurrentHashTable<K, V> {
    inner: RwLock<HashMap<K, V>>,
}

impl<K: Eq + Hash, V> Default for ConcurrentHashTable<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash, V> ConcurrentHashTable<K, V> {
    pub fn new() -> Self {
        Self {
            inner: RwLock::new(HashMap::new()),
        }
    }

    pub fn insert(&self, key: K, value: V) -> bool {
        let mut map = self.inner.write().unwrap();
        if map.contains_key(&key) {
            false
        } else {
            map.insert(key, value);
            true
        }
    }

    pub fn get(&self, key: &K) -> Option<V>
    where
        V: Clone,
    {
        self.inner.read().unwrap().get(key).cloned()
    }

    pub fn remove(&self, key: &K) -> Option<V> {
        self.inner.write().unwrap().remove(key)
    }

    pub fn len(&self) -> usize {
        self.inner.read().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

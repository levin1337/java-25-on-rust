/*
 * Port of OpenJDK 25 HotSpot RBTree
 * (share/utilities/rbTree.hpp)
 */

use std::collections::BTreeMap;

/// Ordered balanced tree mirroring HotSpot 25 `RBTree<K, V>` (`rbTree.hpp`).
#[derive(Clone, Debug)]
pub struct RBTree<K: Ord, V> {
    inner: BTreeMap<K, V>,
}

impl<K: Ord, V> Default for RBTree<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord, V> RBTree<K, V> {
    pub fn new() -> Self {
        Self {
            inner: BTreeMap::new(),
        }
    }

    pub fn upsert(&mut self, key: K, value: V) {
        self.inner.insert(key, value);
    }

    pub fn find(&self, key: &K) -> Option<&V> {
        self.inner.get(key)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.inner.remove(key)
    }

    pub fn closest_leq(&self, key: &K) -> Option<(&K, &V)> {
        self.inner.range(..=key).next_back()
    }

    pub fn closest_gt(&self, key: &K) -> Option<(&K, &V)> {
        use std::ops::Bound;
        self.inner
            .range((Bound::Excluded(key), Bound::Unbounded))
            .next()
    }

    pub fn size(&self) -> usize {
        self.inner.len()
    }
}

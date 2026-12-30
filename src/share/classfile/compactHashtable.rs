/*
 * Port of OpenJDK 25 HotSpot CompactHashtable
 * (share/classfile/compactHashtable.hpp / compactHashtable.cpp)
 *
 * Read-only CDS compact hashtable with 1-entry fast buckets and regular buckets.
 */

/// Compact read-only hashtable entry (`CompactHashtable` backing entry).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactEntry<V> {
    pub hash: u32,
    pub value: V,
}

/// Port of HotSpot `CompactHashtable`.
#[derive(Clone, Debug)]
pub struct CompactHashtable<V> {
    num_buckets: usize,
    num_entries: usize,
    buckets: Vec<Vec<CompactEntry<V>>>,
}

impl<V: Clone> CompactHashtable<V> {
    pub fn build(entries: Vec<(u32, V)>, num_buckets: usize) -> Self {
        let nb = num_buckets.max(1);
        let mut buckets = vec![Vec::new(); nb];
        let count = entries.len();
        for (hash, value) in entries {
            let idx = (hash as usize) % nb;
            buckets[idx].push(CompactEntry { hash, value });
        }
        Self {
            num_buckets: nb,
            num_entries: count,
            buckets,
        }
    }

    pub fn lookup<F>(&self, hash: u32, mut pred: F) -> Option<&V>
    where
        F: FnMut(&V) -> bool,
    {
        let idx = (hash as usize) % self.num_buckets;
        for entry in &self.buckets[idx] {
            if entry.hash == hash && pred(&entry.value) {
                return Some(&entry.value);
            }
        }
        None
    }

    pub fn entry_count(&self) -> usize {
        self.num_entries
    }

    pub fn bucket_count(&self) -> usize {
        self.num_buckets
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_hashtable_lookup() {
        let tbl = CompactHashtable::build(
            vec![(101, "Object"), (202, "String"), (101, "Class")],
            4,
        );
        assert_eq!(tbl.lookup(101, |v| *v == "Class"), Some(&"Class"));
        assert_eq!(tbl.lookup(202, |v| *v == "String"), Some(&"String"));
        assert_eq!(tbl.lookup(999, |_| true), None);
    }
}

/*
 * Port of OpenJDK 25 HotSpot JvmtiTagMapTable
 * (share/prims/jvmtiTagMapTable.hpp / jvmtiTagMapTable.cpp)
 */

use std::collections::HashMap;

/// Object-to-jlong tag mapping table (`JvmtiTagMapTable`).
#[derive(Clone, Debug, Default)]
pub struct JvmtiTagMapTable {
    map: HashMap<usize, i64>,
}

impl JvmtiTagMapTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, obj_addr: usize, tag: i64) {
        if tag == 0 {
            self.map.remove(&obj_addr);
        } else {
            self.map.insert(obj_addr, tag);
        }
    }

    pub fn find(&self, obj_addr: usize) -> i64 {
        self.map.get(&obj_addr).copied().unwrap_or(0)
    }

    pub fn remove(&mut self, obj_addr: usize) -> Option<i64> {
        self.map.remove(&obj_addr)
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jvmti_tag_map_table_crud() {
        let mut t = JvmtiTagMapTable::new();
        t.add(0x1000, 42);
        assert_eq!(t.find(0x1000), 42);
        t.add(0x1000, 0);
        assert_eq!(t.find(0x1000), 0);
        assert!(t.is_empty());
    }
}

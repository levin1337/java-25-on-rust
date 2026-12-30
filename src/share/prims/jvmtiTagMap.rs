/*
 * Port of OpenJDK 25 HotSpot JvmtiTagMap
 * (share/prims/jvmtiTagMap.hpp / jvmtiTagMap.cpp)
 */

use super::jvmtiTagMapTable::JvmtiTagMapTable;

/// Per-JvmtiEnv object tag map & heap-walk coordinator (`JvmtiTagMap`).
#[derive(Clone, Debug, Default)]
pub struct JvmtiTagMap {
    table: JvmtiTagMapTable,
}

impl JvmtiTagMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_tag(&mut self, obj_addr: usize, tag: i64) {
        self.table.add(obj_addr, tag);
    }

    pub fn get_tag(&self, obj_addr: usize) -> i64 {
        self.table.find(obj_addr)
    }

    pub fn is_empty(&self) -> bool {
        self.table.is_empty()
    }
}

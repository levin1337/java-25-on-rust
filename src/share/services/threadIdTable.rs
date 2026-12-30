/*
 * Port of OpenJDK 25 HotSpot ThreadIdTable
 * (share/services/threadIdTable.hpp / threadIdTable.cpp)
 *
 * Concurrent mapping from java.lang.Thread id (jlong) -> JavaThread handle/id.
 */

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

static THREAD_ID_TABLE: OnceLock<Mutex<HashMap<i64, usize>>> = OnceLock::new();

fn table() -> &'static Mutex<HashMap<i64, usize>> {
    THREAD_ID_TABLE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Port of HotSpot `ThreadIdTable`.
pub struct ThreadIdTable;

impl ThreadIdTable {
    pub fn lazy_initialize() {
        let _ = table();
    }

    pub fn add_thread(tid: i64, thread_ptr: usize) -> bool {
        let mut map = table().lock().unwrap();
        if map.contains_key(&tid) {
            false
        } else {
            map.insert(tid, thread_ptr);
            true
        }
    }

    pub fn find_thread_by_tid(tid: i64) -> Option<usize> {
        table().lock().unwrap().get(&tid).copied()
    }

    pub fn remove_thread(tid: i64) -> bool {
        table().lock().unwrap().remove(&tid).is_some()
    }

    pub fn size() -> usize {
        table().lock().unwrap().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thread_id_table_insert_find_remove() {
        let tid = 987654321i64;
        assert!(ThreadIdTable::add_thread(tid, 0xDEAD_BEEF));
        assert_eq!(ThreadIdTable::find_thread_by_tid(tid), Some(0xDEAD_BEEF));
        assert!(ThreadIdTable::remove_thread(tid));
        assert_eq!(ThreadIdTable::find_thread_by_tid(tid), None);
    }
}

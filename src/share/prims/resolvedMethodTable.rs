/*
 * Port of OpenJDK 25 HotSpot ResolvedMethodTable
 * (share/prims/resolvedMethodTable.hpp / resolvedMethodTable.cpp)
 *
 * Weak-handle intern table mapping `Method*` -> `java.lang.invoke.ResolvedMethodName`.
 */

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

static RESOLVED_METHODS: OnceLock<Mutex<HashMap<usize, usize>>> = OnceLock::new();

fn table() -> &'static Mutex<HashMap<usize, usize>> {
    RESOLVED_METHODS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Port of HotSpot `ResolvedMethodTable`.
pub struct ResolvedMethodTable;

impl ResolvedMethodTable {
    pub fn find_method(method_ptr: usize) -> Option<usize> {
        table().lock().unwrap().get(&method_ptr).copied()
    }

    pub fn add_method(method_ptr: usize, rmn_oop: usize) -> usize {
        let mut map = table().lock().unwrap();
        *map.entry(method_ptr).or_insert(rmn_oop)
    }

    pub fn remove_method(method_ptr: usize) -> bool {
        table().lock().unwrap().remove(&method_ptr).is_some()
    }
}

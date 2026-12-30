/*
 * Port of OpenJDK 25 HotSpot StringDedup
 * (share/gc/shared/stringDedup/stringDedup.hpp / stringDedup.cpp)
 */

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

static DEDUP_TABLE: OnceLock<Mutex<HashMap<Vec<u8>, usize>>> = OnceLock::new();

fn table() -> &'static Mutex<HashMap<Vec<u8>, usize>> {
    DEDUP_TABLE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Port of HotSpot `StringDedup` backing byte[] deduplication table.
pub struct StringDedup;

impl StringDedup {
    pub fn deduplicate(bytes: Vec<u8>, array_oop: usize) -> usize {
        let mut map = table().lock().unwrap();
        *map.entry(bytes).or_insert(array_oop)
    }
}

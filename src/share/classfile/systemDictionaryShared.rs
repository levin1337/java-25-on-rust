/*
 * Port of OpenJDK 25 HotSpot SystemDictionaryShared
 * (share/classfile/systemDictionaryShared.hpp / systemDictionaryShared.cpp)
 */

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

static EXCLUDED_CLASSES: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

fn excluded() -> &'static Mutex<HashSet<String>> {
    EXCLUDED_CLASSES.get_or_init(|| Mutex::new(HashSet::new()))
}

/// Port of HotSpot `SystemDictionaryShared` (CDS/AOT shared dictionary coordinator).
pub struct SystemDictionaryShared;

impl SystemDictionaryShared {
    pub fn set_excluded(class_name: &str) {
        excluded().lock().unwrap().insert(class_name.to_string());
    }

    pub fn is_excluded_class(class_name: &str) -> bool {
        excluded().lock().unwrap().contains(class_name)
    }
}

/*
 * Port of OpenJDK 25 HotSpot FinalizerService
 * (share/services/finalizerService.hpp / finalizerService.cpp)
 */

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// Per-class finalizer registration / execution entry (`FinalizerEntry`).
#[derive(Clone, Debug, Default)]
pub struct FinalizerEntry {
    pub class_name: String,
    pub codesource: String,
    pub objects_on_heap: usize,
    pub total_finalizers_run: usize,
}

static FINALIZER_TABLE: OnceLock<Mutex<HashMap<String, FinalizerEntry>>> = OnceLock::new();

fn table() -> &'static Mutex<HashMap<String, FinalizerEntry>> {
    FINALIZER_TABLE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Port of HotSpot `FinalizerService` (JFR `FinalizerStatistics` & `Finalizer` tracking).
pub struct FinalizerService;

impl FinalizerService {
    pub fn on_register(class_name: &str, codesource: &str) {
        let mut map = table().lock().unwrap();
        let entry = map
            .entry(class_name.to_string())
            .or_insert_with(|| FinalizerEntry {
                class_name: class_name.to_string(),
                codesource: codesource.to_string(),
                objects_on_heap: 0,
                total_finalizers_run: 0,
            });
        entry.objects_on_heap += 1;
    }

    pub fn on_complete(class_name: &str) {
        let mut map = table().lock().unwrap();
        if let Some(entry) = map.get_mut(class_name) {
            entry.objects_on_heap = entry.objects_on_heap.saturating_sub(1);
            entry.total_finalizers_run += 1;
        }
    }

    pub fn snapshot() -> Vec<FinalizerEntry> {
        table().lock().unwrap().values().cloned().collect()
    }
}

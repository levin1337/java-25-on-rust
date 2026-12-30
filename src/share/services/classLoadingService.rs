/*
 * Port of OpenJDK 25 HotSpot ClassLoadingService
 * (share/services/classLoadingService.hpp / classLoadingService.cpp)
 */

use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

static VERBOSE: AtomicBool = AtomicBool::new(false);
static CLASSES_LOADED_COUNT: AtomicI64 = AtomicI64::new(0);
static CLASSES_UNLOADED_COUNT: AtomicI64 = AtomicI64::new(0);
static CLASSBYTES_LOADED: AtomicI64 = AtomicI64::new(0);
static CLASSBYTES_UNLOADED: AtomicI64 = AtomicI64::new(0);
static SHARED_CLASSES_LOADED_COUNT: AtomicI64 = AtomicI64::new(0);
static SHARED_CLASSES_UNLOADED_COUNT: AtomicI64 = AtomicI64::new(0);
static SHARED_CLASSBYTES_LOADED: AtomicI64 = AtomicI64::new(0);
static SHARED_CLASSBYTES_UNLOADED: AtomicI64 = AtomicI64::new(0);
static CLASS_METHODS_SIZE: AtomicI64 = AtomicI64::new(0);

/// Port of HotSpot `ClassLoadingService`.
pub struct ClassLoadingService;

impl ClassLoadingService {
    pub fn init() {}

    pub fn set_verbose(verbose: bool) -> bool {
        VERBOSE.swap(verbose, Ordering::AcqRel)
    }

    pub fn get_verbose() -> bool {
        VERBOSE.load(Ordering::Acquire)
    }

    pub fn loaded_class_count() -> i64 {
        CLASSES_LOADED_COUNT.load(Ordering::Relaxed)
    }

    pub fn unloaded_class_count() -> i64 {
        CLASSES_UNLOADED_COUNT.load(Ordering::Relaxed)
    }

    pub fn loaded_class_bytes() -> i64 {
        CLASSBYTES_LOADED.load(Ordering::Relaxed)
    }

    pub fn unloaded_class_bytes() -> i64 {
        CLASSBYTES_UNLOADED.load(Ordering::Relaxed)
    }

    pub fn loaded_shared_class_count() -> i64 {
        SHARED_CLASSES_LOADED_COUNT.load(Ordering::Relaxed)
    }

    pub fn unloaded_shared_class_count() -> i64 {
        SHARED_CLASSES_UNLOADED_COUNT.load(Ordering::Relaxed)
    }

    pub fn loaded_shared_class_bytes() -> i64 {
        SHARED_CLASSBYTES_LOADED.load(Ordering::Relaxed)
    }

    pub fn unloaded_shared_class_bytes() -> i64 {
        SHARED_CLASSBYTES_UNLOADED.load(Ordering::Relaxed)
    }

    pub fn class_method_data_size() -> i64 {
        CLASS_METHODS_SIZE.load(Ordering::Relaxed)
    }

    pub fn notify_class_loaded(size_bytes: usize, shared_class: bool) {
        if shared_class {
            SHARED_CLASSES_LOADED_COUNT.fetch_add(1, Ordering::Relaxed);
            SHARED_CLASSBYTES_LOADED.fetch_add(size_bytes as i64, Ordering::Relaxed);
        } else {
            CLASSES_LOADED_COUNT.fetch_add(1, Ordering::Relaxed);
            CLASSBYTES_LOADED.fetch_add(size_bytes as i64, Ordering::Relaxed);
        }
    }

    pub fn notify_class_unloaded(size_bytes: usize) {
        CLASSES_UNLOADED_COUNT.fetch_add(1, Ordering::Relaxed);
        CLASSBYTES_UNLOADED.fetch_add(size_bytes as i64, Ordering::Relaxed);
    }

    pub fn add_class_method_size(size: i32) {
        CLASS_METHODS_SIZE.fetch_add(size as i64, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_loading_service_counts_loaded_and_unloaded() {
        let before = ClassLoadingService::loaded_class_count();
        ClassLoadingService::notify_class_loaded(4096, false);
        assert_eq!(ClassLoadingService::loaded_class_count(), before + 1);
        let before_unloaded = ClassLoadingService::unloaded_class_count();
        ClassLoadingService::notify_class_unloaded(4096);
        assert_eq!(ClassLoadingService::unloaded_class_count(), before_unloaded + 1);
    }
}

/*
 * Port of OpenJDK 25 HotSpot ClassLoaderData
 * (share/classfile/classLoaderData.hpp / classLoaderData.cpp)
 */

use crate::share::memory::classLoaderMetaspace::ClassLoaderMetaspace;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

/// Per-class-loader metadata & metaspace owner (`ClassLoaderData`).
pub struct ClassLoaderData {
    pub loader_name: String,
    pub is_boot: bool,
    pub has_class_mirror_holder: bool,
    keep_alive: AtomicI32,
    unloading: AtomicBool,
    klasses: Vec<String>,
    metaspace: Option<ClassLoaderMetaspace>,
}

impl ClassLoaderData {
    pub fn new(loader_name: impl Into<String>, is_boot: bool, has_class_mirror_holder: bool) -> Self {
        Self {
            loader_name: loader_name.into(),
            is_boot,
            has_class_mirror_holder,
            keep_alive: AtomicI32::new(if is_boot { 1 } else { 0 }),
            unloading: AtomicBool::new(false),
            klasses: Vec::new(),
            metaspace: None,
        }
    }

    pub fn is_the_null_class_loader_data(&self) -> bool {
        self.is_boot
    }

    pub fn inc_keep_alive(&self) {
        self.keep_alive.fetch_add(1, Ordering::AcqRel);
    }

    pub fn dec_keep_alive(&self) {
        self.keep_alive.fetch_sub(1, Ordering::AcqRel);
    }

    pub fn keep_alive(&self) -> i32 {
        self.keep_alive.load(Ordering::Acquire)
    }

    pub fn is_unloading(&self) -> bool {
        self.unloading.load(Ordering::Acquire)
    }

    pub fn set_unloading(&self, val: bool) {
        self.unloading.store(val, Ordering::Release);
    }

    pub fn add_class(&mut self, klass_name: impl Into<String>) {
        self.klasses.push(klass_name.into());
    }

    pub fn klasses(&self) -> &[String] {
        &self.klasses
    }

    pub fn set_metaspace(&mut self, ms: ClassLoaderMetaspace) {
        self.metaspace = Some(ms);
    }

    pub fn metaspace(&self) -> Option<&ClassLoaderMetaspace> {
        self.metaspace.as_ref()
    }
}

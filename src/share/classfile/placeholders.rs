/*
 * Port of OpenJDK 25 HotSpot PlaceholderTable
 * (share/classfile/placeholders.hpp / placeholders.cpp)
 *
 * Tracks in-progress class loading (LOAD_INSTANCE, LOAD_SUPER, DEFINE_CLASS)
 * to detect circularity (`ClassCircularityError`) and parallel loading.
 */

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassloadAction {
    LoadInstance,
    DetectCircularity,
    DefineClass,
}

/// Entry representing an in-progress class load (`PlaceholderEntry`).
#[derive(Clone, Debug, Default)]
pub struct PlaceholderEntry {
    pub super_name: Option<String>,
    pub load_instance_threads: Vec<u64>,
    pub circularity_threads: Vec<u64>,
    pub define_class_thread: Option<u64>,
}

/// Port of HotSpot `PlaceholderTable`.
#[derive(Clone, Debug, Default)]
pub struct ClassPlaceholderTable {
    entries: HashMap<(usize, String), PlaceholderEntry>,
}

impl ClassPlaceholderTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn find_and_add(
        &mut self,
        loader_id: usize,
        class_name: &str,
        action: ClassloadAction,
        thread_id: u64,
        super_name: Option<&str>,
    ) -> Result<(), &'static str> {
        let entry = self
            .entries
            .entry((loader_id, class_name.to_string()))
            .or_default();
        match action {
            ClassloadAction::LoadInstance => entry.load_instance_threads.push(thread_id),
            ClassloadAction::DetectCircularity => {
                if entry.circularity_threads.contains(&thread_id) {
                    return Err("java/lang/ClassCircularityError");
                }
                entry.circularity_threads.push(thread_id);
                if let Some(s) = super_name {
                    entry.super_name = Some(s.to_string());
                }
            }
            ClassloadAction::DefineClass => {
                entry.define_class_thread = Some(thread_id);
            }
        }
        Ok(())
    }

    pub fn find_and_remove(
        &mut self,
        loader_id: usize,
        class_name: &str,
        action: ClassloadAction,
        thread_id: u64,
    ) {
        let key = (loader_id, class_name.to_string());
        let remove_entry = if let Some(entry) = self.entries.get_mut(&key) {
            match action {
                ClassloadAction::LoadInstance => {
                    if let Some(pos) = entry.load_instance_threads.iter().position(|&t| t == thread_id) {
                        entry.load_instance_threads.remove(pos);
                    }
                }
                ClassloadAction::DetectCircularity => {
                    if let Some(pos) = entry.circularity_threads.iter().position(|&t| t == thread_id) {
                        entry.circularity_threads.remove(pos);
                    }
                }
                ClassloadAction::DefineClass => {
                    if entry.define_class_thread == Some(thread_id) {
                        entry.define_class_thread = None;
                    }
                }
            }
            entry.load_instance_threads.is_empty()
                && entry.circularity_threads.is_empty()
                && entry.define_class_thread.is_none()
        } else {
            false
        };
        if remove_entry {
            self.entries.remove(&key);
        }
    }
}

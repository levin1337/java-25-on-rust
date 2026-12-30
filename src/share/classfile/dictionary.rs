/*
 * Port of OpenJDK 25 HotSpot Dictionary
 * (share/classfile/dictionary.hpp / dictionary.cpp)
 *
 * Per-ClassLoaderData loaded class dictionary mapping class name -> Klass entry.
 */

use std::collections::HashMap;

/// Entry in a per-CLD `Dictionary` (`DictionaryEntry`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DictionaryEntry {
    pub class_name: String,
    pub klass_ptr: usize,
    pub protection_domains: Vec<usize>,
}

/// Port of HotSpot `Dictionary`.
#[derive(Clone, Debug, Default)]
pub struct ClassDictionary {
    entries: HashMap<String, DictionaryEntry>,
}

impl ClassDictionary {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_klass(&mut self, class_name: impl Into<String>, klass_ptr: usize) {
        let name = class_name.into();
        self.entries.insert(
            name.clone(),
            DictionaryEntry {
                class_name: name,
                klass_ptr,
                protection_domains: Vec::new(),
            },
        );
    }

    pub fn find_class(&self, class_name: &str) -> Option<usize> {
        self.entries.get(class_name).map(|e| e.klass_ptr)
    }

    pub fn add_protection_domain(&mut self, class_name: &str, pd_handle: usize) {
        if let Some(entry) = self.entries.get_mut(class_name)
            && !entry.protection_domains.contains(&pd_handle)
        {
            entry.protection_domains.push(pd_handle);
        }
    }

    pub fn contains_protection_domain(&self, class_name: &str, pd_handle: usize) -> bool {
        self.entries
            .get(class_name)
            .is_some_and(|e| e.protection_domains.contains(&pd_handle))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

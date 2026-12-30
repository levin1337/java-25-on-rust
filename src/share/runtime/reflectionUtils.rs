/*
 * Port of OpenJDK 25 HotSpot reflectionUtils
 * (share/runtime/reflectionUtils.hpp / reflectionUtils.cpp)
 *
 * Implements `FilteredField`, `FilteredFieldsMap`, and `FilteredFieldStream`
 * used by `java.lang.Class.getDeclaredFields()` to hide internal VM-injected
 * or security-sensitive fields (e.g. `Throwable.backtrace`,
 * `ConstantPool.constantPoolOop`, `System.security`, `Class.classLoader`).
 */

use std::sync::{Mutex, OnceLock};

/// One hidden field entry (`FilteredField`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilteredField {
    pub klass_name: String,
    pub field_name: String,
}

impl FilteredField {
    pub fn new(klass_name: &str, field_name: &str) -> Self {
        Self {
            klass_name: klass_name.to_string(),
            field_name: field_name.to_string(),
        }
    }
}

fn filtered_fields() -> &'static Mutex<Vec<FilteredField>> {
    static MAP: OnceLock<Mutex<Vec<FilteredField>>> = OnceLock::new();
    MAP.get_or_init(|| {
        Mutex::new(vec![
            FilteredField::new("java/lang/Throwable", "backtrace"),
            FilteredField::new("jdk/internal/reflect/ConstantPool", "constantPoolOop"),
            FilteredField::new("java/lang/System", "security"),
            FilteredField::new("java/lang/Class", "classLoader"),
            FilteredField::new("java/lang/Class", "classData"),
        ])
    })
}

/// HotSpot `FilteredFieldsMap` — registry of reflection-filtered fields.
pub struct FilteredFieldsMap;

impl FilteredFieldsMap {
    pub fn initialize() {
        let _ = filtered_fields();
    }

    /// Registers an additional filtered `(klass_name, field_name)` pair.
    pub fn add(klass_name: &str, field_name: &str) {
        let mut list = filtered_fields().lock().unwrap();
        let entry = FilteredField::new(klass_name, field_name);
        if !list.contains(&entry) {
            list.push(entry);
        }
    }

    /// Returns true if `(klass_name, field_name)` must be hidden from reflection.
    pub fn is_filtered_field(klass_name: &str, field_name: &str) -> bool {
        let list = filtered_fields().lock().unwrap();
        list.iter()
            .any(|f| f.klass_name == klass_name && f.field_name == field_name)
    }

    /// Returns the number of filtered fields for `klass_name`.
    pub fn filtered_fields_count(klass_name: &str) -> usize {
        let list = filtered_fields().lock().unwrap();
        list.iter().filter(|f| f.klass_name == klass_name).count()
    }
}

/// Iterator filtering out hidden VM fields from a class's declared field list
/// (`FilteredFieldStream`).
#[derive(Debug, Clone)]
pub struct FilteredFieldStream<T> {
    klass_name: String,
    items: Vec<(String, T)>,
    index: usize,
    local_only: bool,
}

impl<T> FilteredFieldStream<T> {
    pub fn new(klass_name: &str, items: Vec<(String, T)>, local_only: bool) -> Self {
        let mut stream = Self {
            klass_name: klass_name.to_string(),
            items,
            index: 0,
            local_only,
        };
        stream.skip_filtered();
        stream
    }

    fn skip_filtered(&mut self) {
        while self.index < self.items.len()
            && FilteredFieldsMap::is_filtered_field(&self.klass_name, &self.items[self.index].0)
        {
            self.index += 1;
        }
    }

    #[inline]
    pub fn done(&self) -> bool {
        self.index >= self.items.len()
    }

    #[inline]
    pub fn local_only(&self) -> bool {
        self.local_only
    }

    #[inline]
    pub fn current(&self) -> Option<(&str, &T)> {
        self.items
            .get(self.index)
            .map(|(name, item)| (name.as_str(), item))
    }

    pub fn next(&mut self) {
        if self.index < self.items.len() {
            self.index += 1;
            self.skip_filtered();
        }
    }
}

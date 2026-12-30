/*
 * Port of OpenJDK 25 HotSpot ResolutionErrorTable
 * (share/classfile/resolutionErrors.hpp / resolutionErrors.cpp)
 *
 * Caches failed constant-pool resolution errors per JVMS 5.4.3.
 */

use std::collections::HashMap;

/// Cached resolution error (`ResolutionErrorEntry`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolutionErrorEntry {
    pub error_class: String,
    pub message: String,
    pub nest_host_error: Option<String>,
}

/// Port of HotSpot `ResolutionErrorTable`.
#[derive(Clone, Debug, Default)]
pub struct ResolutionErrorTable {
    entries: HashMap<(usize, u16), ResolutionErrorEntry>,
}

impl ResolutionErrorTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_entry(
        &mut self,
        cp_id: usize,
        cp_index: u16,
        error_class: impl Into<String>,
        message: impl Into<String>,
    ) {
        self.entries.insert(
            (cp_id, cp_index),
            ResolutionErrorEntry {
                error_class: error_class.into(),
                message: message.into(),
                nest_host_error: None,
            },
        );
    }

    pub fn find_entry(&self, cp_id: usize, cp_index: u16) -> Option<&ResolutionErrorEntry> {
        self.entries.get(&(cp_id, cp_index))
    }
}

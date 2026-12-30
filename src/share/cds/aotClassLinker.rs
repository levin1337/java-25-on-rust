/*
 * Port of OpenJDK 25 HotSpot AOTClassLinker
 * (share/cds/aotClassLinker.hpp / aotClassLinker.cpp)
 */

use std::collections::HashSet;

/// Tracks AOT-linked candidate classes eligible for pre-linking in JEP 483 (`AOTClassLinker`).
#[derive(Clone, Debug, Default)]
pub struct AOTClassLinker {
    candidates: HashSet<String>,
}

impl AOTClassLinker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_candidate(&mut self, class_name: impl Into<String>) {
        self.candidates.insert(class_name.into());
    }

    pub fn is_candidate(&self, class_name: &str) -> bool {
        self.candidates.contains(class_name)
    }

    pub fn candidate_count(&self) -> usize {
        self.candidates.len()
    }
}

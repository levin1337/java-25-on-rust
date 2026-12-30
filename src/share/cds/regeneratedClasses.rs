/*
 * Port of OpenJDK 25 HotSpot RegeneratedClasses
 * (share/cds/regeneratedClasses.hpp / regeneratedClasses.cpp)
 */

use std::collections::HashMap;

/// Tracks regenerated LambdaForm holder classes (`RegeneratedClasses`).
#[derive(Clone, Debug, Default)]
pub struct RegeneratedClasses {
    orig_to_regen: HashMap<usize, usize>,
}

impl RegeneratedClasses {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_class(&mut self, orig_klass: usize, regen_klass: usize) {
        self.orig_to_regen.insert(orig_klass, regen_klass);
    }

    pub fn is_regenerated_object(&self, klass: usize) -> bool {
        self.orig_to_regen.values().any(|&v| v == klass)
    }

    pub fn get_regenerated(&self, orig_klass: usize) -> Option<usize> {
        self.orig_to_regen.get(&orig_klass).copied()
    }
}

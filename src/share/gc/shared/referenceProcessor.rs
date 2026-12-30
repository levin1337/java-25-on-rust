/*
 * Port of OpenJDK 25 HotSpot ReferenceProcessor
 * (share/gc/shared/referenceProcessor.hpp / referenceProcessor.cpp)
 */

use crate::share::memory::referenceType::ReferenceType;

/// Discovered reference lists for Soft/Weak/Final/Phantom GC processing (`ReferenceProcessor`).
#[derive(Clone, Debug, Default)]
pub struct ReferenceProcessor {
    pub soft_refs: Vec<usize>,
    pub weak_refs: Vec<usize>,
    pub final_refs: Vec<usize>,
    pub phantom_refs: Vec<usize>,
    pub discovery_enabled: bool,
}

impl ReferenceProcessor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn discover_reference(&mut self, ref_oop: usize, ref_type: ReferenceType) -> bool {
        if !self.discovery_enabled {
            return false;
        }
        match ref_type {
            ReferenceType::Soft => self.soft_refs.push(ref_oop),
            ReferenceType::Weak => self.weak_refs.push(ref_oop),
            ReferenceType::Final => self.final_refs.push(ref_oop),
            ReferenceType::Phantom => self.phantom_refs.push(ref_oop),
            ReferenceType::None => return false,
        }
        true
    }

    pub fn total_discovered(&self) -> usize {
        self.soft_refs.len() + self.weak_refs.len() + self.final_refs.len() + self.phantom_refs.len()
    }

    pub fn clear(&mut self) {
        self.soft_refs.clear();
        self.weak_refs.clear();
        self.final_refs.clear();
        self.phantom_refs.clear();
    }
}

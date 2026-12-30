/*
 * Port of OpenJDK 25 HotSpot MetadataOnStackMark
 * (share/classfile/metadataOnStackMark.hpp / metadataOnStackMark.cpp)
 *
 * Marks on-stack Method/ConstantPool metadata during class redefinition to prevent premature deallocation.
 */

use std::collections::HashSet;

/// Port of HotSpot `MetadataOnStackMark`.
#[derive(Clone, Debug, Default)]
pub struct MetadataOnStackMark {
    marked: HashSet<usize>,
}

impl MetadataOnStackMark {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, metadata_ptr: usize) {
        if metadata_ptr != 0 {
            self.marked.insert(metadata_ptr);
        }
    }

    pub fn is_on_stack(&self, metadata_ptr: usize) -> bool {
        self.marked.contains(&metadata_ptr)
    }

    pub fn clear(&mut self) {
        self.marked.clear();
    }
}

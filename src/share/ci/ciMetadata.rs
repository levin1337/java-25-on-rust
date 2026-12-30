/*
 * Port of OpenJDK 25 HotSpot ciMetadata
 * (share/ci/ciMetadata.hpp / ciMetadata.cpp)
 */

use super::ciBaseObject::CiBaseObject;

/// Compiler-thread-safe wrapper around VM `Metadata*` (`ciMetadata`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiMetadata {
    pub base: CiBaseObject,
    pub metadata_ptr: usize,
    pub is_loaded: bool,
}

impl CiMetadata {
    pub fn new(ident: u32, metadata_ptr: usize) -> Self {
        Self {
            base: CiBaseObject::new(ident),
            metadata_ptr,
            is_loaded: metadata_ptr != 0,
        }
    }

    pub fn is_loaded(&self) -> bool {
        self.is_loaded
    }
}

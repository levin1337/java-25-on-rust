/*
 * Port of OpenJDK 25 HotSpot ArchiveHeapLoader
 * (share/cds/archiveHeapLoader.hpp / archiveHeapLoader.cpp)
 */

/// Loads and patches archived Java heap regions at VM startup (`ArchiveHeapLoader`).
#[derive(Clone, Debug, Default)]
pub struct ArchiveHeapLoader {
    pub is_loaded: bool,
    pub mapped_base: usize,
    pub mapped_size: usize,
    pub narrow_oop_shift: u32,
}

impl ArchiveHeapLoader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn init_mapped(&mut self, base: usize, size: usize, narrow_oop_shift: u32) {
        self.mapped_base = base;
        self.mapped_size = size;
        self.narrow_oop_shift = narrow_oop_shift;
        self.is_loaded = true;
    }

    pub fn is_in_use(&self) -> bool {
        self.is_loaded
    }
}

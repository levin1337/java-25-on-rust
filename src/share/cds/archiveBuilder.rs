/*
 * Port of OpenJDK 25 HotSpot ArchiveBuilder
 * (share/cds/archiveBuilder.hpp / archiveBuilder.cpp)
 */

use super::archiveUtils::PtrMap;
use std::collections::HashMap;

/// RW/RO dump buffer region (`ArchiveBuilder::DumpRegion`).
#[derive(Clone, Debug)]
pub struct DumpRegion {
    pub name: String,
    pub buffer: Vec<u8>,
    pub base_offset: usize,
}

impl DumpRegion {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            buffer: Vec::new(),
            base_offset: 0,
        }
    }

    pub fn allocate(&mut self, size: usize, align: usize) -> usize {
        let align = align.max(1);
        let pad = (align - (self.buffer.len() % align)) % align;
        self.buffer.resize(self.buffer.len() + pad, 0);
        let off = self.buffer.len();
        self.buffer.resize(off + size, 0);
        off
    }

    pub fn used(&self) -> usize {
        self.buffer.len()
    }
}

/// Source-to-buffered metadata mapping entry (`ArchiveBuilder::SourceObjInfo`).
#[derive(Clone, Debug)]
pub struct SourceObjInfo {
    pub src_addr: usize,
    pub buffered_offset: usize,
    pub size_in_bytes: usize,
    pub read_only: bool,
}

/// Port of HotSpot `ArchiveBuilder`.
#[derive(Clone, Debug)]
pub struct ArchiveBuilder {
    pub rw_region: DumpRegion,
    pub ro_region: DumpRegion,
    pub ptrmap: PtrMap,
    pub src_to_info: HashMap<usize, SourceObjInfo>,
    pub klasses: Vec<String>,
    pub symbols: Vec<String>,
}

impl Default for ArchiveBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl ArchiveBuilder {
    pub fn new() -> Self {
        Self {
            rw_region: DumpRegion::new("rw"),
            ro_region: DumpRegion::new("ro"),
            ptrmap: PtrMap::new(1024),
            src_to_info: HashMap::new(),
            klasses: Vec::new(),
            symbols: Vec::new(),
        }
    }

    pub fn gather_klass(&mut self, name: impl Into<String>, src_addr: usize, size: usize) -> usize {
        let off = self.rw_region.allocate(size, 8);
        self.src_to_info.insert(
            src_addr,
            SourceObjInfo {
                src_addr,
                buffered_offset: off,
                size_in_bytes: size,
                read_only: false,
            },
        );
        self.klasses.push(name.into());
        off
    }

    pub fn gather_symbol(&mut self, text: impl Into<String>, src_addr: usize) -> usize {
        let s = text.into();
        let off = self.ro_region.allocate(s.len() + 8, 8);
        self.src_to_info.insert(
            src_addr,
            SourceObjInfo {
                src_addr,
                buffered_offset: off,
                size_in_bytes: s.len() + 8,
                read_only: true,
            },
        );
        self.symbols.push(s);
        off
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_builder_allocates_rw_and_ro_regions() {
        let mut ab = ArchiveBuilder::new();
        let k_off = ab.gather_klass("java/lang/Object", 0x1000, 128);
        let s_off = ab.gather_symbol("java/lang/Object", 0x2000);
        assert_eq!(k_off, 0);
        assert_eq!(s_off, 0);
        assert_eq!(ab.rw_region.used(), 128);
        assert!(ab.ro_region.used() >= 24);
    }
}

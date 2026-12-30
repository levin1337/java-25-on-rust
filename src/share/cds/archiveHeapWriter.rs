/*
 * Port of OpenJDK 25 HotSpot ArchiveHeapWriter
 * (share/cds/archiveHeapWriter.hpp / archiveHeapWriter.cpp)
 */

use std::collections::HashMap;

/// Serializes reachable Java heap subgraphs into the CDS/AOT heap region (`ArchiveHeapWriter`).
#[derive(Clone, Debug, Default)]
pub struct ArchiveHeapWriter {
    pub buffer: Vec<u8>,
    pub source_to_offset: HashMap<usize, usize>,
    pub root_offsets: Vec<usize>,
}

impl ArchiveHeapWriter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_source_obj(&mut self, src_oop: usize, bytes: &[u8]) -> usize {
        if let Some(&off) = self.source_to_offset.get(&src_oop) {
            return off;
        }
        let align = 8;
        let pad = (align - (self.buffer.len() % align)) % align;
        self.buffer.resize(self.buffer.len() + pad, 0);
        let off = self.buffer.len();
        self.buffer.extend_from_slice(bytes);
        self.source_to_offset.insert(src_oop, off);
        off
    }

    pub fn append_root(&mut self, offset: usize) -> usize {
        let idx = self.root_offsets.len();
        self.root_offsets.push(offset);
        idx
    }
}

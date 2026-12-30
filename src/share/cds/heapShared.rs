/*
 * Port of OpenJDK 25 HotSpot HeapShared
 * (share/cds/heapShared.hpp / heapShared.cpp)
 */

use std::collections::HashMap;

/// Archived subgraph entry metadata (`ArchivedKlassSubGraphInfoRecord`).
#[derive(Clone, Debug, Default)]
pub struct ArchivedKlassSubGraphInfoRecord {
    pub klass_name: String,
    pub entry_field_offsets: Vec<i32>,
    pub subgraph_object_klasses: Vec<String>,
    pub is_full_module_graph: bool,
}

/// Port of HotSpot `HeapShared`.
#[derive(Clone, Debug, Default)]
pub struct HeapShared {
    records: HashMap<String, ArchivedKlassSubGraphInfoRecord>,
    roots: Vec<usize>,
}

impl HeapShared {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_subgraph_record(&mut self, rec: ArchivedKlassSubGraphInfoRecord) {
        self.records.insert(rec.klass_name.clone(), rec);
    }

    pub fn get_subgraph_record(&self, klass_name: &str) -> Option<&ArchivedKlassSubGraphInfoRecord> {
        self.records.get(klass_name)
    }

    pub fn append_root(&mut self, oop_handle: usize) -> usize {
        let idx = self.roots.len();
        self.roots.push(oop_handle);
        idx
    }

    pub fn get_root(&self, idx: usize) -> Option<usize> {
        self.roots.get(idx).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heap_shared_tracks_roots_and_subgraphs() {
        let mut hs = HeapShared::new();
        let idx = hs.append_root(0xCAFE);
        assert_eq!(hs.get_root(idx), Some(0xCAFE));
        hs.add_subgraph_record(ArchivedKlassSubGraphInfoRecord {
            klass_name: "java/lang/Integer$IntegerCache".into(),
            entry_field_offsets: vec![16],
            subgraph_object_klasses: vec!["java/lang/Integer".into()],
            is_full_module_graph: false,
        });
        assert!(hs.get_subgraph_record("java/lang/Integer$IntegerCache").is_some());
    }
}

/*
 * Port of OpenJDK 25 HotSpot HeapInspection
 * (share/memory/heapInspection.hpp / heapInspection.cpp)
 *
 * Implements `KlassInfoEntry`, `KlassInfoTable`, `KlassInfoHisto`, and
 * `HeapInspection` for generating `jcmd GC.class_histogram` / `jmap -histo`
 * class instance and byte-size histograms.
 */

use crate::share::memory::allocation::BYTES_PER_WORD;
use std::collections::HashMap;

/// Per-class histogram entry (HotSpot `KlassInfoEntry`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KlassInfoEntry {
    pub klass_name: String,
    pub module_name: Option<String>,
    pub instance_count: usize,
    pub instance_words: usize,
    pub index: isize,
}

impl KlassInfoEntry {
    pub fn new(klass_name: impl Into<String>, module_name: Option<String>) -> Self {
        Self {
            klass_name: klass_name.into(),
            module_name,
            instance_count: 0,
            instance_words: 0,
            index: -1,
        }
    }

    #[inline]
    pub fn add_instance(&mut self, word_size: usize) {
        self.instance_count += 1;
        self.instance_words += word_size;
    }

    #[inline]
    pub const fn count(&self) -> usize {
        self.instance_count
    }

    #[inline]
    pub const fn words(&self) -> usize {
        self.instance_words
    }

    #[inline]
    pub const fn bytes(&self) -> usize {
        self.instance_words * BYTES_PER_WORD
    }
}

/// Hash table aggregating live heap objects by class name (HotSpot `KlassInfoTable`).
#[derive(Debug, Default)]
pub struct KlassInfoTable {
    entries: HashMap<String, KlassInfoEntry>,
    total_instances: usize,
    total_words: usize,
}

impl KlassInfoTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a single heap object of `klass_name` occupying `word_size` HeapWords.
    pub fn record_instance(
        &mut self,
        klass_name: &str,
        module_name: Option<&str>,
        word_size: usize,
    ) {
        let entry = self
            .entries
            .entry(klass_name.to_string())
            .or_insert_with(|| {
                KlassInfoEntry::new(klass_name, module_name.map(|m| m.to_string()))
            });
        entry.add_instance(word_size);
        self.total_instances += 1;
        self.total_words += word_size;
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[inline]
    pub const fn total_instances(&self) -> usize {
        self.total_instances
    }

    #[inline]
    pub const fn total_words(&self) -> usize {
        self.total_words
    }

    pub fn entries(&self) -> impl Iterator<Item = &KlassInfoEntry> {
        self.entries.values()
    }
}

/// Sorted class histogram formatter (HotSpot `KlassInfoHisto`).
#[derive(Debug, Default)]
pub struct KlassInfoHisto {
    elements: Vec<KlassInfoEntry>,
}

impl KlassInfoHisto {
    pub fn from_table(table: &KlassInfoTable) -> Self {
        let mut elements: Vec<KlassInfoEntry> = table.entries().cloned().collect();
        // HotSpot sorts descending by bytes (words), then count, then class name.
        elements.sort_by(|a, b| {
            b.words()
                .cmp(&a.words())
                .then_with(|| b.count().cmp(&a.count()))
                .then_with(|| a.klass_name.cmp(&b.klass_name))
        });
        Self { elements }
    }

    pub fn elements(&self) -> &[KlassInfoEntry] {
        &self.elements
    }

    /// Formats the histogram in standard HotSpot `jcmd GC.class_histogram` layout.
    pub fn format_histogram(&self) -> String {
        let mut out = String::new();
        out.push_str(" num     #instances         #bytes  class name (module)\n");
        out.push_str("-------------------------------------------------------\n");

        let mut total_inst = 0usize;
        let mut total_bytes = 0usize;
        for (idx, entry) in self.elements.iter().enumerate() {
            let bytes = entry.bytes();
            total_inst += entry.count();
            total_bytes += bytes;
            match &entry.module_name {
                Some(m) => out.push_str(&format!(
                    "{:>4}: {:>13} {:>14}  {} ({})\n",
                    idx + 1,
                    entry.count(),
                    bytes,
                    entry.klass_name,
                    m
                )),
                None => out.push_str(&format!(
                    "{:>4}: {:>13} {:>14}  {}\n",
                    idx + 1,
                    entry.count(),
                    bytes,
                    entry.klass_name
                )),
            }
        }
        out.push_str(&format!(
            "Total {:>13} {:>14}\n",
            total_inst, total_bytes
        ));
        out
    }
}

/// Top-level heap inspection coordinator (HotSpot `HeapInspection`).
pub struct HeapInspection;

impl HeapInspection {
    /// Builds and formats a class histogram from a populated `KlassInfoTable`.
    pub fn heap_inspection(table: &KlassInfoTable) -> String {
        let histo = KlassInfoHisto::from_table(table);
        histo.format_histogram()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heap_inspection_sorts_by_bytes_descending() {
        let mut table = KlassInfoTable::new();
        table.record_instance("java.lang.String", Some("java.base"), 4);
        table.record_instance("java.lang.String", Some("java.base"), 4);
        table.record_instance("[B", Some("java.base"), 128);
        table.record_instance("java.lang.Object", Some("java.base"), 2);

        let histo = KlassInfoHisto::from_table(&table);
        assert_eq!(histo.elements().len(), 3);
        assert_eq!(histo.elements()[0].klass_name, "[B");
        assert_eq!(histo.elements()[1].klass_name, "java.lang.String");
        assert_eq!(histo.elements()[1].count(), 2);
        assert_eq!(histo.elements()[2].klass_name, "java.lang.Object");

        let report = HeapInspection::heap_inspection(&table);
        assert!(report.contains("Total"));
        assert!(report.contains("java.lang.String (java.base)"));
    }
}

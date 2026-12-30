/*
 * Port of OpenJDK 25 HotSpot ArchiveUtils
 * (share/cds/archiveUtils.hpp / archiveUtils.cpp)
 */

/// Relocation bitmap & region copy helpers (`ArchiveUtils`, `SharedDataRelocator`).
#[derive(Clone, Debug, Default)]
pub struct PtrMap {
    bits: Vec<u64>,
}

impl PtrMap {
    pub fn new(num_words: usize) -> Self {
        Self {
            bits: vec![0; num_words.div_ceil(64)],
        }
    }

    pub fn set_bit(&mut self, word_index: usize) {
        let w = word_index / 64;
        if w >= self.bits.len() {
            self.bits.resize(w + 1, 0);
        }
        self.bits[w] |= 1u64 << (word_index % 64);
    }

    pub fn is_set(&self, word_index: usize) -> bool {
        let w = word_index / 64;
        w < self.bits.len() && (self.bits[w] & (1u64 << (word_index % 64))) != 0
    }
}

pub struct ArchiveUtils;

impl ArchiveUtils {
    pub fn has_bit_set(map: &PtrMap, word_index: usize) -> bool {
        map.is_set(word_index)
    }
}

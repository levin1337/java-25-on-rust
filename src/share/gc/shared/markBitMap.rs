/*
 * Port of OpenJDK 25 HotSpot MarkBitMap
 * (share/gc/shared/markBitMap.hpp / markBitMap.cpp)
 */

use std::sync::atomic::{AtomicU64, Ordering};

/// Atomic object-marking bitmap (`MarkBitMap`).
pub struct MarkBitMap {
    heap_base: usize,
    shift: u32,
    bits: Vec<AtomicU64>,
}

impl MarkBitMap {
    pub fn new(heap_base: usize, heap_size_bytes: usize, min_obj_align_shift: u32) -> Self {
        let num_bits = heap_size_bytes.div_ceil(1usize << min_obj_align_shift);
        let words = num_bits.div_ceil(64);
        let mut bits = Vec::with_capacity(words);
        for _ in 0..words {
            bits.push(AtomicU64::new(0));
        }
        Self {
            heap_base,
            shift: min_obj_align_shift,
            bits,
        }
    }

    #[inline]
    fn bit_index(&self, addr: usize) -> Option<(usize, u64)> {
        let idx = addr.checked_sub(self.heap_base)? >> self.shift;
        let w = idx / 64;
        (w < self.bits.len()).then_some((w, 1u64 << (idx % 64)))
    }

    pub fn par_mark(&self, addr: usize) -> bool {
        let Some((w, mask)) = self.bit_index(addr) else {
            return false;
        };
        (self.bits[w].fetch_or(mask, Ordering::AcqRel) & mask) == 0
    }

    pub fn is_marked(&self, addr: usize) -> bool {
        self.bit_index(addr)
            .is_some_and(|(w, mask)| (self.bits[w].load(Ordering::Acquire) & mask) != 0)
    }

    pub fn clear(&self) {
        for w in &self.bits {
            w.store(0, Ordering::Relaxed);
        }
    }
}

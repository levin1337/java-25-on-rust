/*
 * Port of OpenJDK 25 HotSpot CardTable
 * (share/gc/shared/cardTable.hpp / cardTable.cpp)
 */

/// Generational card table (`CardTable`, 512 bytes per card by default).
#[derive(Clone, Debug)]
pub struct CardTable {
    heap_base: usize,
    card_shift: u32,
    byte_map: Vec<u8>,
}

impl CardTable {
    pub const CLEAN_CARD: u8 = 0xFF;
    pub const DIRTY_CARD: u8 = 0x00;
    pub const DEFAULT_CARD_SHIFT: u32 = 9; // 512 bytes

    pub fn new(heap_base: usize, heap_size_bytes: usize, card_shift: u32) -> Self {
        let card_size = 1usize << card_shift;
        let num_cards = heap_size_bytes.div_ceil(card_size);
        Self {
            heap_base,
            card_shift,
            byte_map: vec![Self::CLEAN_CARD; num_cards],
        }
    }

    #[inline]
    pub fn index_for(&self, addr: usize) -> Option<usize> {
        let delta = addr.checked_sub(self.heap_base)?;
        let idx = delta >> self.card_shift;
        (idx < self.byte_map.len()).then_some(idx)
    }

    #[inline]
    pub fn mark_dirty(&mut self, addr: usize) {
        if let Some(idx) = self.index_for(addr) {
            self.byte_map[idx] = Self::DIRTY_CARD;
        }
    }

    #[inline]
    pub fn is_dirty(&self, addr: usize) -> bool {
        self.index_for(addr)
            .is_some_and(|idx| self.byte_map[idx] == Self::DIRTY_CARD)
    }

    pub fn clear(&mut self) {
        self.byte_map.fill(Self::CLEAN_CARD);
    }

    pub fn dirty_card_count(&self) -> usize {
        self.byte_map.iter().filter(|&&b| b == Self::DIRTY_CARD).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_table_marks_and_clears() {
        let mut ct = CardTable::new(0x10_0000, 4096, CardTable::DEFAULT_CARD_SHIFT);
        ct.mark_dirty(0x10_0200);
        assert!(ct.is_dirty(0x10_0250));
        assert!(!ct.is_dirty(0x10_0000));
        assert_eq!(ct.dirty_card_count(), 1);
        ct.clear();
        assert_eq!(ct.dirty_card_count(), 0);
    }
}

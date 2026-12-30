/* Port of OpenJDK 25 HotSpot gc/serial/cardTableRS */
#[derive(Clone, Debug, Default)]
pub struct CardTableRS { pub cards: Vec<u8> }
impl CardTableRS {
    pub const CLEAN_CARD: u8 = 0xFF;
    pub const DIRTY_CARD: u8 = 0x00;
    pub fn new(num_cards: usize) -> Self { Self { cards: vec![Self::CLEAN_CARD; num_cards] } }
    pub fn mark_dirty(&mut self, card_idx: usize) { if let Some(c) = self.cards.get_mut(card_idx) { *c = Self::DIRTY_CARD; } }
    pub fn clear_all(&mut self) { self.cards.fill(Self::CLEAN_CARD); }
}

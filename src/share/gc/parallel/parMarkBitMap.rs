/* Port of OpenJDK 25 HotSpot gc/parallel/parMarkBitMap */
#[derive(Clone, Debug, Default)]
pub struct ParMarkBitMap { bits: Vec<u64> }
impl ParMarkBitMap {
    pub fn new(num_bits: usize) -> Self { Self { bits: vec![0; num_bits.div_ceil(64)] } }
    pub fn mark_bit(&mut self, idx: usize) -> bool {
        let w = idx / 64; let m = 1u64 << (idx % 64);
        let prev = (self.bits[w] & m) != 0; self.bits[w] |= m; !prev
    }
    pub fn is_marked(&self, idx: usize) -> bool { (self.bits[idx / 64] & (1u64 << (idx % 64))) != 0 }
    pub fn clear(&mut self) { self.bits.fill(0); }
}

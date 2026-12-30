/* Port of OpenJDK 25 HotSpot gc/parallel/objectStartArray */
#[derive(Clone, Debug, Default)]
pub struct ObjectStartArray { pub blocks: Vec<i8> }
impl ObjectStartArray {
    pub const CLEAN_BLOCK: i8 = -1;
    pub fn new(num_blocks: usize) -> Self { Self { blocks: vec![Self::CLEAN_BLOCK; num_blocks] } }
    pub fn reset(&mut self) { self.blocks.fill(Self::CLEAN_BLOCK); }
}

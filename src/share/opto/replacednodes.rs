/* Port of OpenJDK 25 HotSpot opto/replacednodes (share/opto/replacednodes.{hpp,cpp}) */
/// Tracks `(initial_node, improved_node)` cast replacements across control flow (`ReplacedNodes`).
#[derive(Clone, Debug, Default)]
pub struct ReplacedNodes {
    pairs: Vec<(u32, u32)>,
}
impl ReplacedNodes {
    pub fn record(&mut self, initial: u32, improved: u32) {
        self.pairs.push((initial, improved));
    }
    pub fn len(&self) -> usize {
        self.pairs.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }
}

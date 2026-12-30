/* Port of OpenJDK 25 HotSpot gc/parallel/psPromotionLAB */
#[derive(Clone, Debug, Default)]
pub struct PSPromotionLAB { pub bottom: usize, pub top: usize, pub end: usize }
impl PSPromotionLAB {
    pub fn allocate(&mut self, bytes: usize) -> Option<usize> {
        if self.top + bytes <= self.end { let p = self.top; self.top += bytes; Some(p) } else { None }
    }
}

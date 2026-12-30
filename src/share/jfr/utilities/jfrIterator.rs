/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrIterator */
pub struct JfrIterator<'a, T> { slice: &'a [T], pos: usize }
impl<'a, T> JfrIterator<'a, T> {
    pub fn new(slice: &'a [T]) -> Self { Self { slice, pos: 0 } }
    pub fn has_next(&self) -> bool { self.pos < self.slice.len() }
    pub fn next_item(&mut self) -> Option<&'a T> { let r = self.slice.get(self.pos)?; self.pos += 1; Some(r) }
}

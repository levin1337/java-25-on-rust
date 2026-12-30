/* Port of OpenJDK 25 HotSpot jfr/writers/jfrPosition */
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JfrPosition {
    pub start_pos: usize,
    pub current_pos: usize,
    pub end_pos: usize,
}
impl JfrPosition {
    pub fn used_size(&self) -> usize { self.current_pos.saturating_sub(self.start_pos) }
    pub fn available_size(&self) -> usize { self.end_pos.saturating_sub(self.current_pos) }
}

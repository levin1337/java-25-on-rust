/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrEpochQueue */
#[derive(Clone, Debug)]
pub struct JfrEpochQueue<T> {
    epochs: [Vec<T>; 2],
}
impl<T> Default for JfrEpochQueue<T> {
    fn default() -> Self { Self { epochs: [Vec::new(), Vec::new()] } }
}
impl<T> JfrEpochQueue<T> {
    pub fn enqueue(&mut self, epoch: usize, item: T) { self.epochs[epoch & 1].push(item); }
    pub fn drain_epoch(&mut self, epoch: usize) -> Vec<T> { std::mem::take(&mut self.epochs[epoch & 1]) }
}

/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrLinkedList */
#[derive(Clone, Debug)]
pub struct JfrLinkedList<T> { items: Vec<T> }
impl<T> Default for JfrLinkedList<T> { fn default() -> Self { Self { items: Vec::new() } } }
impl<T> JfrLinkedList<T> {
    pub fn add(&mut self, v: T) { self.items.push(v); }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
}

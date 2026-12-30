/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrDoublyLinkedList */
use std::collections::VecDeque;
#[derive(Clone, Debug)]
pub struct JfrDoublyLinkedList<T> { items: VecDeque<T> }
impl<T> Default for JfrDoublyLinkedList<T> { fn default() -> Self { Self { items: VecDeque::new() } } }
impl<T> JfrDoublyLinkedList<T> {
    pub fn prepend(&mut self, v: T) { self.items.push_front(v); }
    pub fn append(&mut self, v: T) { self.items.push_back(v); }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
}

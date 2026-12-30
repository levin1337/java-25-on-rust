/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrConcurrentLinkedListHost */
use std::sync::Mutex;
pub struct JfrConcurrentLinkedListHost<T> { items: Mutex<Vec<T>> }
impl<T> Default for JfrConcurrentLinkedListHost<T> { fn default() -> Self { Self { items: Mutex::new(Vec::new()) } } }
impl<T> JfrConcurrentLinkedListHost<T> {
    pub fn add(&self, item: T) { self.items.lock().unwrap().push(item); }
    pub fn is_empty(&self) -> bool { self.items.lock().unwrap().is_empty() }
}

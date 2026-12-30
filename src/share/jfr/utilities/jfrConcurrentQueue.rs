/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrConcurrentQueue */
use std::collections::VecDeque;
use std::sync::Mutex;
pub struct JfrConcurrentQueue<T> { q: Mutex<VecDeque<T>> }
impl<T> Default for JfrConcurrentQueue<T> { fn default() -> Self { Self { q: Mutex::new(VecDeque::new()) } } }
impl<T> JfrConcurrentQueue<T> {
    pub fn push(&self, v: T) { self.q.lock().unwrap().push_back(v); }
    pub fn pop(&self) -> Option<T> { self.q.lock().unwrap().pop_front() }
}

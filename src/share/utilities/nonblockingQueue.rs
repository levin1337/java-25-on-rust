/*
 * Port of OpenJDK 25 HotSpot NonblockingQueue
 * (share/utilities/nonblockingQueue.hpp)
 */

use std::collections::VecDeque;
use std::sync::Mutex;

/// Thread-safe FIFO queue mirroring HotSpot `NonblockingQueue<T>`.
pub struct NonblockingQueue<T> {
    queue: Mutex<VecDeque<T>>,
}

impl<T> Default for NonblockingQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> NonblockingQueue<T> {
    pub fn new() -> Self {
        Self {
            queue: Mutex::new(VecDeque::new()),
        }
    }

    pub fn push(&self, item: T) {
        self.queue.lock().unwrap().push_back(item);
    }

    pub fn try_pop(&self) -> Option<T> {
        self.queue.lock().unwrap().pop_front()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.lock().unwrap().is_empty()
    }
}

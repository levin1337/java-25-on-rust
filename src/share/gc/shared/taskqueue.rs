/*
 * Port of OpenJDK 25 HotSpot GenericTaskQueue / OverflowTaskQueue (Work-Stealing GC Queue)
 * (share/gc/shared/taskqueue.hpp / taskqueue.cpp)
 */

use std::collections::VecDeque;
use std::sync::Mutex;

/// Work-stealing GC task queue (`OverflowTaskQueue<E>`).
pub struct OverflowTaskQueue<E> {
    deque: Mutex<VecDeque<E>>,
}

impl<E> Default for OverflowTaskQueue<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E> OverflowTaskQueue<E> {
    pub fn new() -> Self {
        Self {
            deque: Mutex::new(VecDeque::new()),
        }
    }

    pub fn push(&self, elem: E) {
        self.deque.lock().unwrap().push_back(elem);
    }

    pub fn pop_local(&self) -> Option<E> {
        self.deque.lock().unwrap().pop_back()
    }

    pub fn pop_global(&self) -> Option<E> {
        self.deque.lock().unwrap().pop_front()
    }

    pub fn is_empty(&self) -> bool {
        self.deque.lock().unwrap().is_empty()
    }

    pub fn size(&self) -> usize {
        self.deque.lock().unwrap().len()
    }
}

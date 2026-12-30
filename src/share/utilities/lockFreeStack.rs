/*
 * Port of OpenJDK 25 HotSpot LockFreeStack
 * (share/utilities/lockFreeStack.hpp)
 */

use std::sync::Mutex;

/// Thread-safe LIFO stack mirroring HotSpot `LockFreeStack<T>`.
pub struct LockFreeStack<T> {
    stack: Mutex<Vec<T>>,
}

impl<T> Default for LockFreeStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> LockFreeStack<T> {
    pub fn new() -> Self {
        Self {
            stack: Mutex::new(Vec::new()),
        }
    }

    pub fn push(&self, item: T) {
        self.stack.lock().unwrap().push(item);
    }

    pub fn pop(&self) -> Option<T> {
        self.stack.lock().unwrap().pop()
    }

    pub fn pop_all(&self) -> Vec<T> {
        std::mem::take(&mut *self.stack.lock().unwrap())
    }

    pub fn is_empty(&self) -> bool {
        self.stack.lock().unwrap().is_empty()
    }
}

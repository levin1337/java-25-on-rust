/*
 * Port of OpenJDK 25 HotSpot ChunkedList
 * (share/utilities/chunkedList.hpp)
 */

/// Fixed-capacity chunked list (`ChunkedList<T>`).
#[derive(Clone, Debug)]
pub struct ChunkedList<T> {
    values: Vec<T>,
    capacity: usize,
}

impl<T> ChunkedList<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            values: Vec::with_capacity(capacity),
            capacity,
        }
    }

    pub fn push(&mut self, val: T) -> bool {
        if self.values.len() >= self.capacity {
            return false;
        }
        self.values.push(val);
        true
    }

    pub fn is_full(&self) -> bool {
        self.values.len() >= self.capacity
    }

    pub fn size(&self) -> usize {
        self.values.len()
    }

    pub fn values(&self) -> &[T] {
        &self.values
    }
}

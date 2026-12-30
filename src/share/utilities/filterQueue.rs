/*
 * Port of OpenJDK 25 HotSpot FilterQueue
 * (share/utilities/filterQueue.hpp)
 */

use std::collections::VecDeque;

/// Thread-local/filtered FIFO queue (`FilterQueue<E>`).
#[derive(Clone, Debug)]
pub struct FilterQueue<E> {
    items: VecDeque<E>,
}

impl<E> Default for FilterQueue<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E> FilterQueue<E> {
    pub fn new() -> Self {
        Self {
            items: VecDeque::new(),
        }
    }

    pub fn push(&mut self, data: E) {
        self.items.push_back(data);
    }

    pub fn pop<F>(&mut self, mut filter: F) -> Option<E>
    where
        F: FnMut(&E) -> bool,
    {
        let pos = self.items.iter().position(|e| filter(e))?;
        self.items.remove(pos)
    }

    pub fn contains<F>(&self, mut filter: F) -> bool
    where
        F: FnMut(&E) -> bool,
    {
        self.items.iter().any(|e| filter(e))
    }
}

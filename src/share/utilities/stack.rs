/*
 * Port of OpenJDK 25 HotSpot Stack<E>
 * (share/utilities/stack.hpp)
 */

/// Segmented stack mirroring HotSpot `Stack<E>`.
#[derive(Clone, Debug)]
pub struct HotSpotStack<E> {
    items: Vec<E>,
}

impl<E> Default for HotSpotStack<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E> HotSpotStack<E> {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn push(&mut self, elem: E) {
        self.items.push(elem);
    }

    pub fn pop(&mut self) -> Option<E> {
        self.items.pop()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn size(&self) -> usize {
        self.items.len()
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }
}

/*
 * Port of OpenJDK 25 HotSpot LinkedList / LinkedListImpl
 * (share/utilities/linkedlist.hpp)
 */

use std::collections::VecDeque;

/// Port of HotSpot `LinkedListImpl<E>`.
#[derive(Clone, Debug)]
pub struct LinkedListImpl<E> {
    items: VecDeque<E>,
}

impl<E> Default for LinkedListImpl<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E> LinkedListImpl<E> {
    pub fn new() -> Self {
        Self {
            items: VecDeque::new(),
        }
    }

    pub fn add(&mut self, elem: E) {
        self.items.push_front(elem);
    }

    pub fn size(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn iter(&self) -> std::collections::vec_deque::Iter<'_, E> {
        self.items.iter()
    }
}

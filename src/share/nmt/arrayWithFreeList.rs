/*
 * Port of OpenJDK 25 HotSpot ArrayWithFreeList
 * (share/nmt/arrayWithFreeList.hpp)
 */

/// Slot-indexed storage with O(1) embedded free-list recycling (`ArrayWithFreeList`).
#[derive(Clone, Debug)]
pub struct ArrayWithFreeList<T> {
    slots: Vec<Option<T>>,
    free_list: Vec<usize>,
}

impl<T> Default for ArrayWithFreeList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> ArrayWithFreeList<T> {
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            free_list: Vec::new(),
        }
    }

    pub fn allocate(&mut self, value: T) -> usize {
        if let Some(idx) = self.free_list.pop() {
            self.slots[idx] = Some(value);
            idx
        } else {
            let idx = self.slots.len();
            self.slots.push(Some(value));
            idx
        }
    }

    pub fn deallocate(&mut self, idx: usize) -> Option<T> {
        let removed = self.slots.get_mut(idx)?.take()?;
        self.free_list.push(idx);
        Some(removed)
    }

    pub fn at(&self, idx: usize) -> Option<&T> {
        self.slots.get(idx)?.as_ref()
    }

    pub fn at_mut(&mut self, idx: usize) -> Option<&mut T> {
        self.slots.get_mut(idx)?.as_mut()
    }

    pub fn live_count(&self) -> usize {
        self.slots.len() - self.free_list.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn array_with_free_list_recycles_indices() {
        let mut a = ArrayWithFreeList::new();
        let i0 = a.allocate(10);
        let i1 = a.allocate(20);
        assert_eq!(a.deallocate(i0), Some(10));
        let i2 = a.allocate(30);
        assert_eq!(i2, i0);
        assert_eq!(a.at(i1), Some(&20));
        assert_eq!(a.at(i2), Some(&30));
    }
}

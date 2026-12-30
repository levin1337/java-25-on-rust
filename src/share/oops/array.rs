/*
 * Port of OpenJDK 25 HotSpot Array<T> (share/oops/array.hpp)
 *
 * Metaspace-allocated fixed-length array used throughout HotSpot metadata
 * (ConstantPool, InstanceKlass, BSMAttributeEntries, FieldInfoStream, etc.).
 */

use crate::share::utilities::globalDefinitions::{BYTES_PER_WORD, align_up};
use std::fmt;
use std::ops::{Index, IndexMut};

/// Metaspace array wrapper mirroring HotSpot `Array<T>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Array<T> {
    data: Vec<T>,
}

impl<T> Array<T> {
    #[inline]
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    #[inline]
    pub fn with_length(length: usize) -> Self
    where
        T: Default + Clone,
    {
        Self {
            data: vec![T::default(); length],
        }
    }

    #[inline]
    pub fn with_init(length: usize, init: T) -> Self
    where
        T: Clone,
    {
        Self {
            data: vec![init; length],
        }
    }

    #[inline]
    pub fn from_vec(data: Vec<T>) -> Self {
        Self { data }
    }

    #[inline]
    pub fn length(&self) -> usize {
        self.data.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    #[inline]
    pub fn data(&self) -> &[T] {
        &self.data
    }

    #[inline]
    pub fn data_mut(&mut self) -> &mut [T] {
        &mut self.data
    }

    #[inline]
    pub fn at(&self, i: usize) -> &T {
        &self.data[i]
    }

    #[inline]
    pub fn at_mut(&mut self, i: usize) -> &mut T {
        &mut self.data[i]
    }

    #[inline]
    pub fn at_put(&mut self, i: usize, x: T) {
        self.data[i] = x;
    }

    #[inline]
    pub fn adr_at(&self, i: usize) -> *const T {
        &self.data[i] as *const T
    }

    #[inline]
    pub fn adr_at_mut(&mut self, i: usize) -> *mut T {
        &mut self.data[i] as *mut T
    }

    /// Searches from the end of the array (matching HotSpot `Array<T>::index_of`).
    pub fn index_of(&self, x: &T) -> Option<usize>
    where
        T: PartialEq,
    {
        self.data.iter().rposition(|elem| elem == x)
    }

    #[inline]
    pub fn find(&self, x: &T) -> Option<usize>
    where
        T: PartialEq,
    {
        self.index_of(x)
    }

    #[inline]
    pub fn contains(&self, x: &T) -> bool
    where
        T: PartialEq,
    {
        self.index_of(x).is_some()
    }

    #[inline]
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.data.iter()
    }

    #[inline]
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.data.iter_mut()
    }

    /// HotSpot `Array<T>::byte_sizeof(length)` formula.
    #[inline]
    pub const fn byte_sizeof(length: usize) -> usize {
        let header = size_of::<i32>();
        let aligned_base = align_up(header, align_of::<T>());
        aligned_base + length * size_of::<T>()
    }

    /// HotSpot `Array<T>::size(length)` in heap words.
    #[inline]
    pub const fn size_in_words(length: usize) -> usize {
        align_up(Self::byte_sizeof(length), BYTES_PER_WORD) / BYTES_PER_WORD
    }

    #[inline]
    pub fn size(&self) -> usize {
        Self::size_in_words(self.data.len())
    }
}

impl<T> Default for Array<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Index<usize> for Array<T> {
    type Output = T;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        &self.data[index]
    }
}

impl<T> IndexMut<usize> for Array<T> {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.data[index]
    }
}

impl<T> From<Vec<T>> for Array<T> {
    #[inline]
    fn from(data: Vec<T>) -> Self {
        Self { data }
    }
}

impl<T: fmt::Display> fmt::Display for Array<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Array(len={})", self.data.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn array_basic_ops() {
        let mut arr = Array::with_init(4, 10u32);
        arr.at_put(2, 42);
        assert_eq!(*arr.at(2), 42);
        assert_eq!(arr.index_of(&42), Some(2));
        assert!(arr.contains(&10));
        assert!(!arr.contains(&99));
        assert!(arr.size() >= 2);
    }
}

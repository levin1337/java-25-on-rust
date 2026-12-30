/*
 * Port of OpenJDK 25 HotSpot cache-line padding utilities
 * (share/memory/padded.hpp / padded.inline.hpp)
 *
 * Prevents false sharing between concurrent threads accessing adjacent
 * hot fields or array elements.
 */

use std::ops::{Deref, DerefMut};

/// Default CPU cache line size in bytes (HotSpot `DEFAULT_CACHE_LINE_SIZE`).
pub const DEFAULT_CACHE_LINE_SIZE: usize = 64;

/// Wrapper that aligns `T` to a 64-byte cache line boundary and pads its
/// footprint to a multiple of `DEFAULT_CACHE_LINE_SIZE` (HotSpot `Padded<T>`).
#[repr(C, align(64))]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Padded<T> {
    pub value: T,
}

impl<T> Padded<T> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self { value }
    }

    #[inline]
    pub fn into_inner(self) -> T {
        self.value
    }
}

impl<T> Deref for Padded<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T> DerefMut for Padded<T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}

/// Pads the end of `T` to a cache line boundary (HotSpot `PaddedEnd<T>`).
pub type PaddedEnd<T> = Padded<T>;

/// Cache-line padded contiguous array (HotSpot `PaddedArray<T>`).
#[derive(Debug)]
pub struct PaddedArray<T> {
    data: Vec<Padded<T>>,
}

impl<T: Default> PaddedArray<T> {
    pub fn create(length: usize) -> Self {
        let mut data = Vec::with_capacity(length);
        for _ in 0..length {
            data.push(Padded::new(T::default()));
        }
        Self { data }
    }
}

impl<T> PaddedArray<T> {
    pub fn create_with<F: FnMut(usize) -> T>(length: usize, mut init: F) -> Self {
        let mut data = Vec::with_capacity(length);
        for i in 0..length {
            data.push(Padded::new(init(i)));
        }
        Self { data }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.data.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    #[inline]
    pub fn get(&self, index: usize) -> Option<&T> {
        self.data.get(index).map(|p| &p.value)
    }

    #[inline]
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        self.data.get_mut(index).map(|p| &mut p.value)
    }
}

/// Cache-line padded 2D array (HotSpot `Padded2DArray<T>`).
#[derive(Debug)]
pub struct Padded2DArray<T> {
    rows: usize,
    cols: usize,
    data: Vec<Padded<T>>,
}

impl<T: Default> Padded2DArray<T> {
    pub fn create(rows: usize, cols: usize) -> Self {
        let total = rows.saturating_mul(cols);
        let mut data = Vec::with_capacity(total);
        for _ in 0..total {
            data.push(Padded::new(T::default()));
        }
        Self { rows, cols, data }
    }
}

impl<T> Padded2DArray<T> {
    #[inline]
    pub fn rows(&self) -> usize {
        self.rows
    }

    #[inline]
    pub fn cols(&self) -> usize {
        self.cols
    }

    #[inline]
    pub fn get(&self, row: usize, col: usize) -> Option<&T> {
        if row < self.rows && col < self.cols {
            self.data.get(row * self.cols + col).map(|p| &p.value)
        } else {
            None
        }
    }

    #[inline]
    pub fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut T> {
        if row < self.rows && col < self.cols {
            self.data.get_mut(row * self.cols + col).map(|p| &mut p.value)
        } else {
            None
        }
    }
}

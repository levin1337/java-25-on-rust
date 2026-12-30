/*
 * Port of OpenJDK 25 HotSpot ValueObjArray
 * (share/utilities/valueObjArray.hpp)
 */

/// Fixed-size inline array wrapper (`ValueObjArray<T, N>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueObjArray<T, const N: usize> {
    data: [T; N],
}

impl<T, const N: usize> ValueObjArray<T, N> {
    pub const fn new(data: [T; N]) -> Self {
        Self { data }
    }

    pub fn at(&self, index: usize) -> &T {
        &self.data[index]
    }

    pub fn at_mut(&mut self, index: usize) -> &mut T {
        &mut self.data[index]
    }

    pub const fn count(&self) -> usize {
        N
    }
}

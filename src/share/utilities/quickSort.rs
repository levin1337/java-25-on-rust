/*
 * Port of OpenJDK 25 HotSpot QuickSort
 * (share/utilities/quickSort.hpp)
 */

/// Port of HotSpot `QuickSort::sort`.
pub struct QuickSort;

impl QuickSort {
    pub fn sort<T, F>(array: &mut [T], mut cmp: F)
    where
        F: FnMut(&T, &T) -> std::cmp::Ordering,
    {
        array.sort_by(|a, b| cmp(a, b));
    }
}

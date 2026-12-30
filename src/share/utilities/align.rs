/*
 * Port of OpenJDK 25 HotSpot utilities/align
 * (share/utilities/align.hpp)
 */

#[inline]
pub const fn is_aligned(size: usize, alignment: usize) -> bool {
    debug_assert!(alignment.is_power_of_two());
    (size & (alignment - 1)) == 0
}

#[inline]
pub const fn align_down(size: usize, alignment: usize) -> usize {
    debug_assert!(alignment.is_power_of_two());
    size & !(alignment - 1)
}

#[inline]
pub const fn align_up(size: usize, alignment: usize) -> usize {
    debug_assert!(alignment.is_power_of_two());
    (size + (alignment - 1)) & !(alignment - 1)
}

#[inline]
pub const fn is_aligned_u64(size: u64, alignment: u64) -> bool {
    (size & (alignment - 1)) == 0
}

#[inline]
pub const fn align_up_u64(size: u64, alignment: u64) -> u64 {
    (size + (alignment - 1)) & !(alignment - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn align_up_down_and_check() {
        assert!(is_aligned(64, 16));
        assert!(!is_aligned(65, 16));
        assert_eq!(align_down(65, 16), 64);
        assert_eq!(align_up(65, 16), 80);
    }
}

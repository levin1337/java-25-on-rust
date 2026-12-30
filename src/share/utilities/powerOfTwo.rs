/*
 * Port of OpenJDK 25 HotSpot utilities/powerOfTwo
 * (share/utilities/powerOfTwo.hpp)
 */

#[inline]
pub const fn is_power_of_2(x: usize) -> bool {
    x.is_power_of_two()
}

#[inline]
pub const fn exact_log2(x: usize) -> u32 {
    debug_assert!(x.is_power_of_two());
    x.trailing_zeros()
}

#[inline]
pub const fn log2i(x: usize) -> u32 {
    debug_assert!(x > 0);
    (usize::BITS - 1) - x.leading_zeros()
}

#[inline]
pub const fn round_up_power_of_2(x: usize) -> usize {
    x.next_power_of_two()
}

#[inline]
pub const fn round_down_power_of_2(x: usize) -> usize {
    debug_assert!(x > 0);
    1usize << log2i(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_of_two_ops() {
        assert!(is_power_of_2(1024));
        assert_eq!(exact_log2(1024), 10);
        assert_eq!(round_up_power_of_2(1000), 1024);
        assert_eq!(round_down_power_of_2(1000), 512);
    }
}

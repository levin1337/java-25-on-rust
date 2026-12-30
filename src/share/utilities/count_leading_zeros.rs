/*
 * Port of OpenJDK 25 HotSpot utilities/count_leading_zeros
 * (share/utilities/count_leading_zeros.hpp)
 */

#[inline]
pub const fn count_leading_zeros_u32(x: u32) -> u32 {
    x.leading_zeros()
}

#[inline]
pub const fn count_leading_zeros_u64(x: u64) -> u32 {
    x.leading_zeros()
}

#[inline]
pub const fn count_leading_zeros_usize(x: usize) -> u32 {
    x.leading_zeros()
}
